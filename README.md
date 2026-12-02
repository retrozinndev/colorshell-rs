# colorshell (rust)
This is a WIP rewrite of the colorshell desktop shell for Hyprland in the Rust Programming Language.
I(retrozinndev) am doing this because, in my honest opinion, GJS and TypeScript are great for small
progams, but not that great for stuff that require efficiency and responsiveness, hence I'm making
this rewrite. Also, I really like the idea of learning rust along the way, so this is also a reason
for me to do this.

If you don't see the point in this rewrite and want to keep the GJS version working, you might look
into forking the original repo and making your own colorshell! We are in the open-source world anyways,
so you're allowed to fork the project as the license(BSD-3) allows you to.

I'm also changing the license of the project back to the MIT License. I know that I made a pretty
unintelligent move on changing the license from MIT to BSD-3. I mainly did so because I wanted to
make it a different thing than only my dotfiles(back then, the colorshell repo used to be just my
dotfiles with ags configs), but there was actually no other good reason to be doing so.

Thank you so much for being interested in colorshell! 💖 <br>
Soon, you'll see the new version fully up and working(i hope) :3

## Development
Just like you see in much of the rust projects out there, we use `cargo`!

### Structure
- `src/`: where we store project files, mainly code
- `data/`: external data, like icons and stuff
- `scripts/`: directory where the justfiles are stored(helper scripts)
### Cloning
```zsh
git clone git@github.com:retrozinndev/colorshell-rs.git
```
### Build
```zsh
cargo build # add `--release` if you want a release-targeted build
```
### Run
```zsh
cargo run
```
