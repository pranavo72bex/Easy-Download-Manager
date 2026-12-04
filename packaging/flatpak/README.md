# EDM as a Flatpak (gaps row H31)

`io.github.pranavo72bex.EDM.yml` builds EDM from this repository and runs it with a small set
of rights: the network, the window (Wayland or X11, the GPU), the tray icon, the Secret Service
for saved passwords, and the Download folder (`xdg-download`). It has no access to the person's
home folder: another folder is chosen in the file chooser, which hands over that one folder.

What is not done, and why:

* The browser hand-off. A browser outside the sandbox starts EDM's native host by a path, and
  the sandbox hides it. A Flatpak EDM takes links pasted in Add URL, and the magnet and
  `.torrent` links the desktop hands it (docs/decisions.md, 2026-12-05).
* The build has not been run: `flatpak-builder` is not installed where this was written. The
  manifest's rights are checked by `crates/edm-gpui/tests/packaging.rs`.
* Flathub wants the crates vendored (`flatpak-cargo-generator Cargo.lock`) and no network at
  build time; this manifest fetches them as it builds.
