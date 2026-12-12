# Not Enough Animations

A native Horizon mod by **CayMac** that brings essential third-person player animations to Horizon:

- **Eating & Drinking**: Smoothly lifts food, potions, milk, and stews directly to your mouth with natural chewing motions and subtle head nodding.
- **Two-Handed Map Holding**: Realistically holds maps with both hands in front of the chest while reading, complete with gentle breathing motion.
- **Ladder & Vine Climbing**: Displays authentic hand-over-hand climbing animations and stepping leg motions while scaling ladders, vines, and scaffolding.
- **Boat Rowing**: Synchronizes arm rowing movements with the boat's oars while steering across water.
- **Full In-Game Configuration**: Every animation can be toggled individually in `Options > Mods > Not Enough Animations`.
- **Zero Impact on Vanilla Mechanics**: Purely visual animations that never alter server mechanics, hitboxes, combat timings, or movement speed.

## License
MIT License - Copyright (c) 2026 CayMac

## Current Horizon SDK

The native source in `src/` replaces the legacy loader. The old signed `.hnmod` files are historical releases. Use the revision pinned in `horizon-mod.toml` for the current source.

The mod updates each player's own Horizon body pose after vanilla animation. Existing emotes take priority. Eating and drinking follow the active hand and item animation. Maps leave an occupied hand free. Climbing uses current climbable state, and the driver's arms follow the two paddle clocks independently. The unbound **Toggle Animations** control changes the same master switch shown on the settings page.

This port covers CayMac's four animation families. It does not include every animation in the separate Java mod, such as crawling, falling, lanterns and horseback poses.

With the matching SDK, run `cargo horizon-mod check`, `cargo test --lib` and `cargo horizon-mod build`. The Horizon launcher’s native build also compiles the player model adapter against the game.
