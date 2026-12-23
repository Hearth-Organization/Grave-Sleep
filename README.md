# Gravesleep

England, 1347. You are Sir Roland Vane, a household knight of Lord Aldric of Ashford. Every night you sleep, you dream
you are one of the dead. The living think the dead can see them and smell them. The dead can only hear.

Made in [Hearth Engine](https://github.com/Hearth-Organization/hearth-engine) (Rust). In progress.

## Building it

Clone Hearth Engine's `hearth/main` branch beside this folder as `hearth-engine`, then:

    python3 tools/fetch_textures.py                 # photo textures (Poly Haven, CC0)
    cargo run --release                             # play
    cargo run --release --bin gravesleep_view shots # pictures of the barony
    cargo run --release -- --walk walk              # Roland walks to town by himself, saving pictures (a test)

`HOUR=20` in front of any of them starts at that hour.

W A S D and the mouse, Shift to run, Ctrl to crouch, Space to jump, Esc to pause; a controller works too.
