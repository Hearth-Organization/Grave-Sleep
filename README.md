# Gravesleep

England, 1347. You are Sir Roland Vane, a household knight of Lord Aldric of Ashford. Every night you sleep, you dream
you are one of the dead. The living think the dead can see them and smell them. The dead can only hear.

Made in [Hearth Engine](https://github.com/Hearth-Organization/hearth-engine) (Rust). In progress.

## Building it

Clone Hearth Engine's `hearth/main` branch beside this folder as `hearth-engine`, then:

    python3 tools/fetch_textures.py                 # photo textures (Poly Haven, CC0)
    cargo run --release --bin gravesleep_view shots # pictures of the barony
