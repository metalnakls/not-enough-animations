# Not Enough Animations

Read [README.md](README.md) for user behavior, limits and build commands. The native SDK pin and game entry point live in `horizon-mod.toml`.

- `src/lib.rs` registers settings and the unbound toggle control. Client settings feed a single snapshot of the five switches.
- `src/frame.rs` runs before frame extraction. `src/glue.rs` reads each player's hand, movement and vehicle state, then attaches or removes only this mod's `BodyPose` overlay. Leave other emotes intact.
- `src/runtime.rs` applies rotations to the six player parts. Keep the pose data independent of engine types and test hand selection, animation timing and settings there. On a permitted client run check local and remote players together, including armor and 3D skins.

## MCR pushes

W authorizes automatic fast-forward pushes after each commit and a sync
check at the end of each turn for this project, including all its mods.
This covers metalnakls-owned public and private repositories and forks.
Verify the outgoing commits and the live destination before pushing, then
verify the remote tip. Use the existing named branch on the owned remote.
If HEAD is detached, the destination is unclear, or earlier unpublished
work lacks approval, keep the commits local and report the blocker.
Never push to third-party upstreams or force-push. Branch creation, tags,
PRs, Pages deployments and releases require separate approval.
