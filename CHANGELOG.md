# Changelog

Earlier versions are described on their [release pages](https://git.syntaxbyexample.com/intpa/ssbu-online-deluxe-rewrite/releases).

## v0.10.12

- Fixes a memory error. Each time the plugin created a thread or a condition variable (which threads use to wait for each other), it wrote past the end of the memory it had reserved. This could cause rare random crashes. The plugin is now built with a corrected standard library.
- No feature, setting or behaviour changes.
