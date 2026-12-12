# Not Enough Animations

Read [README.md](README.md) for user behavior, limits and build commands. The native SDK pin and game entry point live in `horizon-mod.toml`.

- `src/lib.rs` registers settings and the unbound toggle control. Client settings feed a single snapshot of the five switches.
- `src/frame.rs` runs before frame extraction. `src/glue.rs` reads each player's hand, movement and vehicle state, then attaches or removes only this mod's `BodyPose` overlay. Leave other emotes intact.
- `src/runtime.rs` applies rotations to the six player parts. Keep the pose data independent of engine types and test hand selection, animation timing and settings there. On a permitted client run check local and remote players together, including armor and 3D skins.
