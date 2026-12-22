# Swift 1.2.0 and Rust 2.0.0

Both release builds, measured on the same Apple silicon Mac with macOS 27 and one 1920 x 1080 display on December 21, 2026.

| | Swift 1.2.0 | Rust 2.0.0 | Better |
| --- | ---: | ---: | :-: |
| CPU time per action | 13.9 ms | 11.3 ms | Rust, 19% less |
| Shortcut to window in place, typical | 6 ms | 7 ms | Similar |
| Memory after 48 actions | 17.9 MB | 16.9 MB | Rust, 1 MB less |
| Memory when idle | 12.8 MB | 14.1 MB | Swift, 1 MB less |
| CPU when idle | almost none | almost none | Similar |
| Memory with Preferences open | 38 MB | 73 MB, web view included | Swift |
| App memory after Preferences closes | 37 MB | 33 to 40 MB, plus WebKit helpers | Similar |
| Time to start | 69 ms | 99 ms | Swift, 30 ms less |
| App size | 0.8 MB | 8.8 MB | Swift |
| Center lands in the center | No, 31 points off | Yes | Rust |

The Rust version does each action with less CPU. It does not feel faster: both versions move a window in less than one frame at 60 Hz. The web view explains the larger app and the extra memory while Preferences is open.

The first action after launch took 62 to 80 ms in both versions.

## Method

- Actions: 2 runs of 48 actions for each version, in alternation. A test window received real key events and recorded when its frame last changed. The overlay was on.
- Start: median of 10 starts for each version, until macOS reports that the app finished launching.
- Memory: physical footprint. The Preferences and size figures come from one to three measurements.
- The final 2.0.0 build differs from the measured one only in a Preferences detail: the web view menu is off.
