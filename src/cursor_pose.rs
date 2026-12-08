//! Geometry for an already resolved **single submission**. All native offsets
//! below are for 13.0.5. There are no guest pointers or recording lookups here.
//! The caller must join the adjusted-anchor publication, primary model update,
//! co-bound scene, cursor root and each pass by owner and recording lifetime.
//! Equal coordinates do not establish any of those identities.

pub type Matrix = [[f32; 4]; 4];
pub type AffineRows = [[f32; 4]; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoseError {
    Extent,
    NonFinite,
}

#[derive(Clone, Copy, Debug)]
pub struct SubmittedAnchor {
    /// Actual XYZ published at main+0x154e720 for this actor/update. Includes
    /// the native height/attachment adjustment; the raw posture is not enough.
    pub adjusted_world: [f32; 3],
    /// Primary setter path only: `None` if worker+0x788 is zero; otherwise
    /// XYZ from worker+0x180. At main+0x35c5d54..0x35c5da4 the setter input
    /// starts with worker+0x140 and conditionally adds this translation. Use
    /// the same offset on the adjusted anchor; subtracting two rounded model
    /// translations need not recover it. `None` does no floating-point add.
    pub enabled_render_offset: Option<[f32; 3]>,
}

#[derive(Clone, Copy, Debug)]
pub struct PaneMapping {
    /// Native vectors at main+0x1396178 and +0x1396180. Do not substitute the
    /// emulator's framebuffer size or infer the layout origin from its size.
    pub half_extent: [f32; 2],
    pub axis_scale: [f32; 2],
    /// Signed X addend and Y minuend at main+0x13961b4 and +0x13961bc.
    pub x_bias: f32,
    pub y_origin: f32,
}

fn finite<const N: usize>(v: [f32; N]) -> Result<[f32; N], PoseError> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(v)
    } else {
        Err(PoseError::NonFinite)
    }
}

// One separately rounded product followed by three single-precision FMLAs.
// In particular neither the initial product nor the last homogeneous term can
// be replaced by fma with an implicit +0 or elided for an identity transform.
fn dot(a: [f32; 4], b: [f32; 4]) -> f32 {
    let xy = a[1].mul_add(b[1], a[0] * b[0]);
    let xyz = a[2].mul_add(b[2], xy);
    a[3].mul_add(b[3], xyz)
}

/// `view` and `projection` are **column-major**: the scene bound alongside
/// this model (view at scene+0, projection at +0xc0 on the qualified route).
pub fn project_anchor(
    anchor: SubmittedAnchor,
    view: &Matrix,
    projection: &Matrix,
    mapping: PaneMapping,
) -> Result<[f32; 2], PoseError> {
    let world = match anchor.enabled_render_offset {
        Some(offset) => core::array::from_fn(|i| anchor.adjusted_world[i] + offset[i]),
        None => anchor.adjusted_world,
    };
    let clip = |r: usize| {
        // main+0x13956fc..0x1395760 removes the X/Y jitter lanes of
        // projection columns 2,3 *before* multiplying projection by view.
        let row = [
            projection[0][r],
            projection[1][r],
            if r < 2 { 0.0 } else { projection[2][r] },
            if r < 2 { 0.0 } else { projection[3][r] },
        ];
        let [x, y, z, t] = view.map(|col| dot(row, col));
        // main+0x139609c..0x1396140: unlike the matrix product, the
        // point transform rounds all three products *before* addition.
        t + ((world[0] * x + world[1] * y) + world[2] * z)
    };
    let [mut x, mut y, w] = finite([clip(0), clip(1), clip(3)])?;
    if w != 0.0 {
        x /= w;
        y /= w;
    }
    // main+0x1396188..0x13961cc. Preserve both rounded viewport operations;
    // cancelling the recenter with the preceding add changes the result.
    let [hw, hh] = mapping.half_extent;
    let screen_x = hw + (x * hw) * mapping.axis_scale[0];
    let screen_y = hh + (y * hh) * mapping.axis_scale[1];
    finite([screen_x + mapping.x_bias, mapping.y_origin - screen_y])
}

/// Origins expressed in the **same layout-global axes as this pass's native
/// translation**. `recorded` belongs to the calculated matrix that supplied
/// the visible leaf, not necessarily the latest local XY on the root pane.
/// If an ancestor transforms published coordinates, the caller must apply it
/// to the submitted root first. No assumption about a particular layout's
/// axes, centering, child offsets, or visibility can resolve these inputs.
/// This translates the *recorded* attachment; it does not recreate local
/// precision that was already lost when the native matrix was rounded.
#[derive(Clone, Copy, Debug)]
pub struct LayoutRoots {
    pub recorded: [f32; 2],
    pub submitted: [f32; 2],
}

impl LayoutRoots {
    fn place(self, leaf: [f32; 2]) -> Result<[f32; 2], PoseError> {
        finite(self.recorded)?;
        finite(self.submitted)?;
        finite(leaf)?;
        finite(core::array::from_fn(|i| {
            let old = self.recorded[i];
            let new = self.submitted[i];
            if old.to_bits() == new.to_bits() {
                leaf[i] // no movement on this axis, including its sign bit
            } else {
                let attachment = leaf[i] - old;
                if attachment == 0.0 {
                    new
                } else {
                    new + attachment
                }
            }
        }))
    }
}

/// Write one private material vertex range. `reserved_bytes` is the measured
/// logical extent (main+0x56550: 560 plus the material's vertex extension),
/// not the allocator stride or the size of the portion captured by a trace.
/// Both slices are exact ranges. On any error the destination is untouched.
pub fn write_material(
    native: &[u8],
    private: &mut [u8],
    reserved_bytes: usize,
    roots: LayoutRoots,
) -> Result<(), PoseError> {
    if reserved_bytes < 560 || native.len() != reserved_bytes || private.len() != reserved_bytes {
        return Err(PoseError::Extent);
    }
    // 64-byte projection followed by native row-major 3x4 pane matrix.
    // The leaf translations at +0x4c/+0x5c include animation and attachment.
    let at = |i: usize| f32::from_le_bytes(core::array::from_fn(|j| native[i + j]));
    let [x, y] = roots.place([at(0x4c), at(0x5c)])?;
    private.copy_from_slice(native);
    private[0x4c..0x50].copy_from_slice(&x.to_le_bytes());
    private[0x5c..0x60].copy_from_slice(&y.to_le_bytes());
    Ok(())
}

/// Actual arguments to main+0x79380 for this pass; **row-major** throughout.
/// `aligned_pane` is the first affine input *after* native text alignment /
/// flip at main+0x62d30..0x62fd0. Do not flip it again or reconstruct it
/// from an observed upright label. `local` is the optional second 3x4 at
/// args+0x20; a present identity is distinct from no second multiply.
#[derive(Clone, Copy, Debug)]
pub struct GlyphInputs<'a> {
    pub projection: &'a Matrix,
    pub aligned_pane: &'a AffineRows,
    pub local: Option<&'a AffineRows>,
}

fn times_affine(left: &Matrix, right: &AffineRows) -> Matrix {
    left.map(|row| {
        core::array::from_fn(|c| {
            dot(
                row,
                [
                    right[0][c],
                    right[1][c],
                    right[2][c],
                    if c == 3 { 1.0 } else { 0.0 },
                ],
            )
        })
    })
}

/// The geometric portion is `projection * aligned_pane * local` (when
/// present). Even for the linear columns of the second product, the native
/// FMLA of the first product's translation with +0 can affect a zero's sign.
/// Preserve all 64 non-geometric bytes, from each pass's OWN source. The
/// vertex/fragment binds at main+0x7aca4/0x7accc use that same pass's block.
pub fn write_glyph(
    native: &[u8],
    private: &mut [u8],
    glyph: GlyphInputs<'_>,
    roots: LayoutRoots,
) -> Result<(), PoseError> {
    if native.len() != 128 || private.len() != 128 {
        return Err(PoseError::Extent);
    }
    let mut a = *glyph.aligned_pane;
    [a[0][3], a[1][3]] = roots.place([a[0][3], a[1][3]])?;
    let projected = times_affine(glyph.projection, &a);
    // main+0x793ec..0x79450: execute even for an identity local.
    let output = match glyph.local {
        Some(local) => times_affine(&projected, local),
        None => projected,
    };
    if !output.iter().flatten().all(|x| x.is_finite()) {
        return Err(PoseError::NonFinite);
    }
    let (words, _) = private[..64].as_chunks_mut::<4>();
    for (word, value) in words.iter_mut().zip(output.iter().flatten()) {
        *word = value.to_le_bytes();
    }
    private[64..].copy_from_slice(&native[64..]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: Matrix = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    const UNIT_PANE: PaneMapping = PaneMapping {
        half_extent: [1.0, 1.0],
        axis_scale: [1.0, -1.0],
        x_bias: -1.0,
        y_origin: 1.0,
    };

    fn anchor(xyz: [f32; 3]) -> SubmittedAnchor {
        SubmittedAnchor {
            adjusted_world: xyz,
            enabled_render_offset: None,
        }
    }

    #[test]
    fn submitted_adjusted_anchor_uses_enabled_offset_and_cobound_scene() {
        let view = [
            [1.0, 2.0, 0.0, 0.0],
            [-1.0, 1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0, 0.0],
            [1.0, -3.0, 0.0, 1.0],
        ];
        let projection = [
            [2.0, 1.0, 0.0, 0.0],
            [-1.0, 3.0, 0.0, 0.0],
            [991.0, -137.0, 1.0, 1.0],
            [-37.0, 41.0, 0.0, 2.0],
        ];
        let map = PaneMapping {
            half_extent: [10.0, 16.0],
            x_bias: -8.0,
            y_origin: 14.0,
            ..UNIT_PANE
        };
        let pose = SubmittedAnchor {
            adjusted_world: [0.75, -1.5, 1.25],
            enabled_render_offset: Some([0.25, 3.5, 0.75]),
        };
        // World (1,2,2) -> view (2,1,2,1) -> clip (3,5,2,4).
        assert_eq!(
            project_anchor(pose, &view, &projection, map),
            Ok([9.5, 18.0])
        );

        // These two actors can share raw root X=2^24. A unit offset rounds
        // away in the submitted model X, but not at this adjusted anchor X.
        // The subtraction (effective - raw) would silently lose the offset.
        let raw = anchor([0.5, 9.5, -4.0]);
        let effective = SubmittedAnchor {
            enabled_render_offset: Some([1.0, -2.0, 0.0]),
            ..raw
        };
        assert_eq!(project_anchor(raw, &ID, &ID, UNIT_PANE), Ok([0.5, 9.5]));
        assert_eq!(
            project_anchor(effective, &ID, &ID, UNIT_PANE),
            Ok([1.5, 7.5])
        );
    }

    #[test]
    fn scene_product_is_fused_but_world_dot_and_viewport_round_separately() {
        let e = f32::EPSILON;
        let e2 = e * e;
        let mut p = [[0.0; 4]; 4];
        p[0][0] = 1.0;
        p[1][0] = 1.0 + e;
        p[3][3] = e2;
        let mut v = [[0.0; 4]; 4];
        v[3] = [-1.0, 1.0 - e, 0.0, 1.0];
        // One fused accumulation gives -e² in the X translation; W=e².
        assert_eq!(
            project_anchor(anchor([0.0; 3]), &v, &p, UNIT_PANE),
            Ok([-1.0, 0.0])
        );
        v[0][0] = -1.0;
        v[1][0] = 1.0 + e;
        v[3] = [0.0, 0.0, 0.0, e2];
        // Move exactly the same cancellation into the point transform. Its
        // products round BEFORE addition, so the X numerator is exactly zero.
        assert_eq!(
            project_anchor(anchor([1.0, 1.0 - e, 0.0]), &v, &ID, UNIT_PANE),
            Ok([0.0; 2])
        );
        // The pixel-space sum rounds back to one before it is recentered.
        assert_eq!(
            project_anchor(anchor([e * 0.25, 0.0, 0.0]), &ID, &ID, UNIT_PANE),
            Ok([0.0; 2])
        );
    }

    #[test]
    fn homogeneous_divide_uses_exact_zero_and_accepts_negative_w() {
        let mut p = ID;
        for (w, xy) in [(0.0, [4.0, -2.0]), (-2.0, [-2.0, 1.0])] {
            p[3][3] = w;
            assert_eq!(
                project_anchor(anchor([4.0, -2.0, 0.0]), &ID, &p, UNIT_PANE),
                Ok(xy)
            );
        }
        p[3][3] = f32::MIN_POSITIVE;
        assert_eq!(
            project_anchor(anchor([p[3][3], -p[3][3], 0.0]), &ID, &p, UNIT_PANE),
            Ok([1.0, -1.0])
        );
        assert_eq!(
            project_anchor(anchor([f32::MAX; 3]), &ID, &p, UNIT_PANE),
            Err(PoseError::NonFinite)
        );
        p[3][3] = f32::INFINITY;
        assert_eq!(
            project_anchor(anchor([1.0; 3]), &ID, &p, UNIT_PANE),
            Err(PoseError::NonFinite)
        );
    }

    fn put(block: &mut [u8], offset: usize, value: f32) {
        block[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn material_rebases_leaf_and_preserves_every_other_byte_through_extension() {
        for extension in [0, 129] {
            let extent = 560 + extension;
            let mut source: Vec<u8> = (0..extent).map(|i| (i * 53 + 7) as u8).collect();
            put(&mut source, 76, 42.5);
            put(&mut source, 92, -17.0);
            let roots = LayoutRoots {
                recorded: [40.0, -24.0],
                submitted: [-19.0, 31.5],
            };
            let mut expected = source.clone();
            put(&mut expected, 76, -16.5);
            put(&mut expected, 92, 38.5);
            let mut dest = vec![0xcd; extent + 2];
            write_material(&source, &mut dest[1..=extent], extent, roots).unwrap();
            assert_eq!(dest[1..=extent], expected);
            assert_eq!((dest[0], dest[extent + 1]), (0xcd, 0xcd));
        }
    }

    #[test]
    fn same_recorded_origin_different_submissions_place_both_private_draws() {
        let mut native_material = [0u8; 560];
        put(&mut native_material, 76, -1.5);
        put(&mut native_material, 92, 7.5);
        let aligned = [[1.0, 0.0, 0.0, -1.5], [0.0, -1.0, 0.0, 7.5], ID[2]];
        let glyph = GlyphInputs {
            projection: &ID,
            aligned_pane: &aligned,
            local: None,
        };
        let native_glyph: [u8; 128] = core::array::from_fn(|i| i as u8);
        let mut camera = ID;
        camera[3][0] = -5.0;
        for (view, offset, leaf) in [
            (&ID, None, [10.5f32, 17.5f32]),
            (&camera, Some([-2.0, 1.0, 0.0]), [3.5, 18.5]),
        ] {
            // Same actor publication (includes height), two pre-resolved sets
            // of inputs. Neither an old equal position nor an equal pointer
            // is sufficient to select the submission's scene and worker state.
            let pose = SubmittedAnchor {
                adjusted_world: [10.0, 14.0, 0.0],
                enabled_render_offset: offset,
            };
            let submitted = project_anchor(pose, view, &ID, UNIT_PANE).unwrap();
            let roots = LayoutRoots {
                recorded: [-2.0, 4.0],
                submitted,
            };
            let mut mat = [0; 560];
            let mut text = [0; 128];
            write_material(&native_material, &mut mat, native_material.len(), roots).unwrap();
            write_glyph(&native_glyph, &mut text, glyph, roots).unwrap();
            assert_eq!(mat[76..80], leaf[0].to_le_bytes());
            assert_eq!(mat[92..96], leaf[1].to_le_bytes());
            assert_eq!(text[12..16], leaf[0].to_le_bytes());
            assert_eq!(text[28..32], leaf[1].to_le_bytes());
        }
    }

    #[test]
    fn glyphs_keep_native_alignment_second_transform_and_each_pass_style() {
        let p = [
            [2.0, 1.0, 0.0, 5.0],
            [-1.0, 3.0, 2.0, -2.0],
            [1.0, 0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0, 1.0],
        ];
        let pane = [
            [1.0, -2.0, 0.0, 10.0],
            [3.0, 0.0, 1.0, -5.0],
            [0.0, 1.0, 2.0, 4.0],
        ];
        let local = [
            [2.0, 0.0, 0.0, 3.0],
            [1.0, 1.0, 0.0, 2.0],
            [0.0, -1.0, 1.0, -1.0],
        ];
        // Hand-composed columns. The local origin (3,2,-1) enters the pane
        // at (9,3,4); adding the root movement (2,3) takes it to (11,6,4).
        let original: Matrix = [
            [6.0, -5.0, 1.0, 26.0],
            [20.0, -3.0, 7.0, 6.0],
            [1.0, -3.0, 2.0, 13.0],
            [6.0, -1.0, 1.0, 4.0],
        ];
        let roots = LayoutRoots {
            recorded: [8.0, -11.0],
            submitted: [10.0, -8.0],
        };
        for pass in [0x3d, 0xa6] {
            let mut source: [u8; 128] = core::array::from_fn(|i| (i as u8).wrapping_mul(71) ^ pass);
            for (i, &f) in original.iter().flatten().enumerate() {
                put(&mut source, 4 * i, f);
            }
            let mut expected = source;
            for (row, f) in [33.0, 13.0, 15.0, 7.0].into_iter().enumerate() {
                put(&mut expected, 16 * row + 12, f);
            }
            let mut dest = [0xe9; 130];
            let glyph = GlyphInputs {
                projection: &p,
                aligned_pane: &pane,
                local: Some(&local),
            };
            write_glyph(&source, &mut dest[1..129], glyph, roots).unwrap();
            assert_eq!(dest[1..129], expected);
            assert_eq!((dest[0], dest[129]), (0xe9, 0xe9));
        }
    }

    #[test]
    fn present_identity_glyph_matrix_is_observable_on_signed_zero() {
        let mut p = ID;
        p[2] = [-0.0; 4];
        let a = [[-1.0, 0.0, 0.0, 0.0], ID[1], ID[2]];
        let identity = [ID[0], ID[1], ID[2]];
        let roots = LayoutRoots {
            recorded: [0.0; 2],
            submitted: [1.0; 2],
        };
        for (local, expected_z) in [(None, -0.0f32), (Some(&identity), 0.0)] {
            let glyph = GlyphInputs {
                projection: &p,
                aligned_pane: &a,
                local,
            };
            let mut dest = [0; 128];
            write_glyph(&[0xf1; 128], &mut dest, glyph, roots).unwrap();
            assert_eq!(dest[44..48], expected_z.to_le_bytes());
        }
    }

    #[test]
    fn glyph_translation_sign_can_change_a_linear_lane_in_the_second_product() {
        let mut p = ID;
        p[0] = [1.0, -0.0, -0.0, -0.0];
        let pane = [[-1.0, -0.0, -0.0, -1.0], ID[1], ID[2]];
        let local = [ID[0], ID[1], ID[2]];
        let glyph = GlyphInputs {
            projection: &p,
            aligned_pane: &pane,
            local: Some(&local),
        };
        for (x, sign) in [(-1.0, -0.0f32), (1.0, 0.0)] {
            let roots = LayoutRoots {
                recorded: [-1.0, 0.0],
                submitted: [x, 0.0],
            };
            let mut dest = [0xf2; 128];
            write_glyph(&[0x66; 128], &mut dest, glyph, roots).unwrap();
            // The second dot for cell [0][1] ends with fma(x, +0, -0).
            assert_eq!(dest[4..8], sign.to_le_bytes());
            assert_eq!(dest[12..16], x.to_le_bytes());
            assert_eq!(dest[64..], [0x66; 64]);
        }
    }

    #[test]
    fn wrong_extent_or_nonfinite_geometry_fails_before_any_destination_write() {
        let roots = LayoutRoots {
            recorded: [0.0; 2],
            submitted: [2.0; 2],
        };
        let source = [0u8; 589];
        let mut dest = [0xdb; 589];
        for (src, dst, reserved) in [
            (559, 559, 559),
            (588, 589, 589),
            (589, 588, 589),
            (589, 589, 588),
            (589, 589, usize::MAX),
        ] {
            assert_eq!(
                write_material(&source[..src], &mut dest[..dst], reserved, roots),
                Err(PoseError::Extent)
            );
            assert!(dest.iter().all(|&v| v == 0xdb));
        }
        let bad_root = LayoutRoots {
            submitted: [0.0, f32::NAN],
            ..roots
        };
        assert_eq!(
            write_material(&source, &mut dest, 589, bad_root),
            Err(PoseError::NonFinite)
        );
        let pane = [ID[0], ID[1], ID[2]];
        let mut p = ID;
        p[3][0] = f32::MAX;
        let glyph = GlyphInputs {
            projection: &p,
            aligned_pane: &pane,
            local: None,
        };
        for (src, dst) in [(127, 128), (128, 127), (129, 128), (128, 129)] {
            assert_eq!(
                write_glyph(&source[..src], &mut dest[..dst], glyph, roots),
                Err(PoseError::Extent)
            );
        }
        // First three rows are finite; the fourth row overflows during composition.
        assert_eq!(
            write_glyph(&source[..128], &mut dest[..128], glyph, roots),
            Err(PoseError::NonFinite)
        );
        assert!(dest.iter().all(|&v| v == 0xdb));
    }
}
