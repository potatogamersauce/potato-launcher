#!/bin/bash
# build.sh engine | launcher | installer     (see README.md for what is needed)
set -e; cd "$(dirname "$0")"; export MSYS2_ARG_CONV_EXCL='*'; mkdir -p out
engine() { cd engine; local h; h="$(cygpath -w "${CARGO_HOME:-$HOME/.cargo}")"; CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$h=cargo"$'\x1f'"--remap-path-prefix=$(cygpath -w "$PWD")=potato" LARP_BUILD=5.0.5 CARGO_TARGET_DIR=target/final cargo build --release --locked -p larp; cd ..; }
launcher() { bash launcher/build.sh "$PWD/out/Potato.exe" winexe; }
csc() { local out="$1" extra=("${@:2}") W='C:/Windows/Microsoft.NET/Framework64/v4.0.30319' r=() d; for d in mscorlib System System.Core System.Xml System.Xaml System.Windows.Forms System.IO.Compression System.IO.Compression.FileSystem Microsoft.CSharp 'WPF/WindowsBase' 'WPF/PresentationCore' 'WPF/PresentationFramework' 'WPF/UIAutomationProvider' 'WPF/UIAutomationTypes'; do r+=("-r:$W/$d.dll"); done
 dotnet "$(cygpath -w "$(ls -d /c/Program\ Files/dotnet/sdk/8.*/Roslyn/bincore/csc.dll | tail -1)")" -nologo -noconfig -nostdlib+ -langversion:latest -optimize+ -platform:x64 -target:winexe -win32icon:launcher/potato.ico -win32manifest:launcher/setup/app.manifest -res:launcher/ui/theme.xaml,theme.xaml -res:launcher/potato.png,potato.png -res:launcher/dusk.jpg,dusk.jpg "${extra[@]}" "${r[@]}" -out:"$out" launcher/setup/Setup.cs; }
installer() {
 for f in D3D12/D3D12Core.dll SDL3.dll msvcp140.dll vcruntime140.dll vcruntime140_1.dll; do [ -f "redist/$f" ] || { echo "redist/$f is missing, see redist/README.md"; exit 1; }; done
 [ -f out/Potato.exe ] || launcher; [ -f engine/target/final/release/larp.exe ] || engine; [ -e out/stage ] && { echo "out/stage is there already: move it away first"; exit 1; }
 S=out/stage; mkdir -p $S/engines/fast $S/licences/engine $S/licences/parts; cp out/Potato.exe $S/; cp launcher/setup/{potato.ini,controls.ini,README.txt} $S/; cp -r launcher/setup/defaults $S/defaults
 cp engine/target/final/release/larp.exe redist/*.dll $S/engines/fast/; cp -r redist/D3D12 engine/target/shader-replace $S/engines/fast/; py -I launcher/setup/no-rays.py engine/target/shader-replace engine/target/shader-replace-no-rays $S/engines/fast/shader-replace-no-rays; py -I launcher/setup/shader-id.py engine $S/engines/fast
 cp LICENSE $S/licences/engine/LICENSE.txt; cp NOTICE CREDITS.md engine/POTATO-CHANGES.md $S/licences/engine/; cp licences/* $S/licences/parts/
 git archive -o $S/source.zip HEAD; csc $S/Uninstall.exe; (cd $S && powershell -NoProfile -Command "Compress-Archive -Path * -DestinationPath ../files.zip -Force"); csc out/Potato-Setup.exe -res:out/files.zip,files.zip; rm out/files.zip; ls -la out/Potato-Setup.exe
}
case "$1" in engine|launcher|installer) "$1";; *) echo "build.sh engine | launcher | installer"; exit 1;; esac
