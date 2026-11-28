pkgname=m994ctl
pkgver=0.1.0
pkgrel=1
pkgdesc="Конфигуратор мыши Redragon M994 3-Mode для Linux (GUI + CLI + фикс 25мс)"
arch=('x86_64')
license=('MIT')
depends=('gcc-libs' 'glibc' 'libglvnd' 'libxkbcommon' 'wayland' 'libinput')
makedepends=('rust' 'cargo')
backup=('etc/libinput/local-overrides.quirks')
install=m994ctl.install
source=()

build() {
  cd "$startdir"
  cargo build --release --locked
}

package() {
  cd "$startdir"
  install -Dm755 target/release/m994ctl "$pkgdir/usr/bin/m994ctl"
  install -Dm755 target/release/m994gui "$pkgdir/usr/bin/m994gui"
  install -Dm644 assets/logo.png "$pkgdir/usr/share/pixmaps/m994gui.png"

  install -Dm644 /dev/stdin "$pkgdir/usr/share/applications/m994gui.desktop" << 'EOF'
[Desktop Entry]
Name=Redragon M994
Comment=Конфигуратор мыши Redragon M994
Exec=m994gui
Icon=m994gui
Terminal=false
Type=Application
Categories=Settings;HardwareSettings;
EOF

  install -Dm644 /dev/stdin "$pkgdir/etc/udev/rules.d/99-m994.rules" << 'EOF'
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="25a7", ATTRS{idProduct}=="fa7b", MODE="0660", GROUP="wheel", TAG+="uaccess"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="25a7", ATTRS{idProduct}=="fa7c", MODE="0660", GROUP="wheel", TAG+="uaccess"
EOF

  install -Dm644 /dev/stdin "$pkgdir/etc/libinput/local-overrides.quirks" << 'EOF'
[Disable Mouse Debounce]
MatchUdevType=mouse
ModelBouncingKeys=1
EOF
}