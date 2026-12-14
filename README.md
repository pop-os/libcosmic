# LIBCOSMIC

A cross-platform GUI platform toolkit based on iced. Used for creating apps and applets with the COSMIC platform libraries for any operating system, including the COSMIC™ desktop.

> Windows and Mac developers welcome to submit fixes and improvements for their platforms.

## Documentation

- [API Documentation](https://pop-os.github.io/libcosmic/cosmic/): Automatically generated from this repository via `cargo doc`
- [libcosmic Book](https://pop-os.github.io/libcosmic-book/): A reference for learning libcosmic
- [Discussions](https://github.com/pop-os/libcosmic/discussions): For discussions about libcosmic
- [COSMIC Epoch](https://github.com/pop-os/cosmic-epoch): The official COSMIC project and its first party apps

## COSMIC Orbit

[COSMIC Orbit](https://orbit.system76.com) is a community-driven organization for community-developed apps and applets for the COSMIC desktop.

- [Projects](https://orbit.system76.com/#projects): A catalog of community-developed apps and applets.
- [Contribute](https://orbit.system76.com/contribute/): Submit your own app and applet to the catalog.
- [Develop](https://orbit.system76.com/develop/): A guide for building your first app or applet.
- [GitHub](https://github.com/cosmic-ext-orbit): Contribute to community-developed apps and applets.

Those who want to transfer their project to Orbit may [contact the maintainers on Mattermost](https://github.com/cosmic-ext-orbit#join-the-organization).

## Templates

- https://github.com/pop-os/cosmic-app-template: Application project template
- https://github.com/pop-os/cosmic-applet-template: Panel applet project template

## Dependencies

While libcosmic is written entirely in Rust, some of its dependencies may require shared system library headers to be installed.
On Pop!_OS, the following dependencies are all that's necessary to compile a typical COSMIC project:

```sh
sudo apt install just libwayland-dev libxkbcommon-dev pkg-config rust-all
```

Reference the `Build-Depends` section of a project's `debian/control` file for the full list of dependencies needed by a project.

## Made-for-COSMIC Flatpak IDs

While preparing Flatpak packaging for a project, to identify a project as a COSMIC Application add `<id>com.system76.CosmicApplication</id>` to the provides section of the project's metainfo.

```xml
<provides>
  <id>com.system76.CosmicApplication</id>
</provides>
```

For COSMIC Applets, use `com.system76.CosmicApplet`.

```xml
<provides>
  <id>com.system76.CosmicApplet</id>
</provides>
```

## Publishing

> Before submission, ensure that the app or applet is not violating section 5 of the [COSMIC trademark policy](https://github.com/pop-os/cosmic-epoch/blob/master/TRADEMARK.md).

Applets must be submitted to the official [COSMIC Flatpak](https://github.com/pop-os/cosmic-flatpak/) repository. This repository can be added to the system through the COSMIC Store if it is not already installed by the OS.

Applications may be submitted to [Flathub](https://docs.flathub.org/docs/for-app-authors/submission). Desktop-specific components—such as COSMIC applets—are not permitted on Flathub so make sure to submit them to the COSMIC Flatpak repository instead.

## Examples

Some examples are included in the [examples](./examples) directory to to kickstart your
COSMIC adventure. To run them, you need to clone the repository with the following commands:

```sh
git clone --recurse-submodules https://github.com/pop-os/libcosmic
cd libcosmic
```

If you have already cloned the repository, run these to sync with the latest updates:

```sh
git fetch origin
git checkout master
git reset --hard origin/master
cargo update
```

The examples may then be run by their cargo project names, such as `just run application`.

## Cargo Features

Available cargo features to choose from:

- `a11y`: Experimental accessibility support.
- `animated-image`: Enables animated images from the image crate.
- `debug`: Enables addtional debugging features.
- `highlighter`: Enables a syntax highlighter module in `cosmic::iced`.
- `markdown`: Enables the markdown widget in `cosmic::widget`.
- `multi-window`: Required to enable multi-app windows; including popups.
- `qr_code`: enables the QR code widget in `cosmic::widget`.
- `rfd`: Cross-platform file dialogs
  - On Linux systems, `xdg-portal` should be preferred over `rfd`.
- `single-instance` (Linux): Prevent multiple app launches from spawning multiple instances.
- `smol`: Use the smol async runtime over the `tokio` default.
- `tokio`: Uses tokio as the preferred async runtime (default).
- `wayland` (Linux): Enables additional wayland client features (compatible with `winit`)
- `winit`: Cross-platform and X11 client window support.
- `wgpu`: GPU accelerated rendering with WGPU.
  - By default, softbuffer is used for software rendering.
- `xdg-portal` (Linux): Enables XDG portal dialog integrations.
  - Alternatively, use `rfd` for cross-platform file dialogs

## Licence

Licensed under the [Mozilla Public License 2.0](https://choosealicense.com/licenses/mpl-2.0).

## Contact

- [Mattermost](https://chat.pop-os.org/)
- [Mastodon](https://fosstodon.org/@pop_os_official)
- [Reddit](https://www.reddit.com/r/pop_os/)
- [Twitter](https://twitter.com/pop_os_official)
- [Instagram](https://www.instagram.com/pop_os_official)
