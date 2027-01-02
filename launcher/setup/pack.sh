#!/bin/bash
# Makes the installer, the portable zip and the project folder from finished builds.
# Usage: pack.sh <output folder that is not there yet>
# CLASSIC, NATIVE, PACK: the folders with larp.exe, with potato_native.dll and potato-native.exe, and with potato-pack.exe
# SHADERS: the folder with the two shader-replace folders that were tested in the game. Never the ones a build makes: they differ, and
# gave black squares in 5.0.5 and in 6.0.0.
# PRIVATE: more words that must not be in it (names, addresses). BASE: an installed Potato. Its replacement shaders for Classic and the files from Microsoft and SDL are taken as they are.
set -e; cd "$(dirname "$0")/../.."; E="$PWD"; L="$E/potato-launcher"; V=6.0.1; O="${1:?the output folder}"; S="$O/stage"; R="$O/Potato-repo"
CLASSIC="${CLASSIC:-$E/target/release}"; NATIVE="${NATIVE:-$E/native/target/release}"; PACK="${PACK:-$E/native/pack/target/release}"; BASE="${BASE:-$E/../..}"; SHADERS="${SHADERS:-$BASE/engines/fast}"
for f in "$CLASSIC/larp.exe" "$NATIVE/potato_native.dll" "$NATIVE/potato-native.exe" "$PACK/potato-pack.exe"; do [ -f "$f" ] || { echo "not built: $f"; exit 1; }; done
[ -z "$(git status --porcelain --untracked-files=no)" ] || { echo "there are changes that are not committed"; exit 1; }
[ -e "$O" ] && { echo "$O is there already: move it away first"; exit 1; }
mkdir -p "$S"/engines/{fast,native} "$S"/licences/{engine,parts} "$R"/{engine,licences}
CSC() { local out="$1" extra=("${@:2}") W='C:/Windows/Microsoft.NET/Framework64/v4.0.30319' r=() d; for d in mscorlib System System.Core System.Xml System.Xaml System.Windows.Forms System.IO.Compression System.IO.Compression.FileSystem Microsoft.CSharp 'WPF/WindowsBase' 'WPF/PresentationCore' 'WPF/PresentationFramework' 'WPF/UIAutomationProvider' 'WPF/UIAutomationTypes'; do r+=("-r:$W/$d.dll"); done
 (cd "$L"; dotnet "$(cygpath -w "$(ls -d /c/Program\ Files/dotnet/sdk/8.*/Roslyn/bincore/csc.dll | tail -1)")" -nologo -noconfig -nostdlib+ -langversion:latest -optimize+ -platform:x64 -target:winexe -win32icon:potato.ico -win32manifest:setup/app.manifest -res:ui/theme.xaml,theme.xaml -res:potato.png,potato.png -res:dusk.jpg,dusk.jpg "${extra[@]}" "${r[@]}" -out:"$(cygpath -w "$out")" setup/Setup.cs); }

# ---- the project folder: what is needed to build Potato, nothing of the player's
git archive HEAD -- . ':!launcher' ':!potato-launcher' ':!assets' ':!README.md' ':!AGENTS.md' ':!.agent' ':!ENGINE_REVIEW_AND_IMPLEMENTATION_PLAN.md' ':!docs/launchers' ':!docs/releases.md' | tar -x -C "$R/engine"
git archive --prefix=launcher/ HEAD:potato-launcher | tar -x -C "$R"
cp LICENSE NOTICE CREDITS.md "$R/"; cp "$L/setup/repo-readme.md" "$R/README.md"; cp "$L/setup/repo-gitignore" "$R/.gitignore"; cp "$L/setup/release-notes.md" "$R/CHANGELOG.md"; cp "$L/setup/how-to-release.md" "$R/RELEASING.md"; cp "$L/setup/repo-build.sh" "$R/build.sh"
mkdir -p "$R/redist"; cp "$L/setup/redist-readme.md" "$R/redist/README.md"; cp "$L/setup/sdl-licence.txt" "$R/licences/SDL3-licence.txt"; cp "$BASE/licences/stable/D3D12-licence.txt" "$R/licences/" 2>/dev/null || true
printf '# Every file exactly as it is: the engine names its shaders by their bytes.\n* -text\n' > "$R/.gitattributes"

# ---- what a new install gets
MORE= bash "$L/build.sh" "$S/Potato.exe" winexe; cp "$L/setup/potato.ini" "$L/setup/README.txt" "$S/"; cp docs/controls.example.ini "$S/controls.ini"
# The lists of shaders the game really draws: without them a first start makes all 83,000 before it shows anything.
cp -r "$L/setup/defaults" "$S/"; [ "$(wc -l < "$S/defaults/drawn-pipelines.txt")" -gt 10000 ] || { echo "defaults/drawn-pipelines.txt is missing or too short"; exit 1; }
cp "$CLASSIC/larp.exe" "$S/engines/fast/"; cp -r "$SHADERS/shader-replace" "$SHADERS/shader-replace-no-rays" "$S/engines/fast/"; rm -rf "$S"/engines/fast/shader-replace*/rt-counts
cp "$SHADERS"/{shaders.id,shaders-no-rays.id} "$S/engines/fast/" 2>/dev/null || true
cp "$NATIVE"/{potato_native.dll,potato-native.exe} "$PACK/potato-pack.exe" "$S/engines/native/"
for d in fast native; do cp "$BASE"/engines/fast/{SDL3,msvcp140,vcruntime140,vcruntime140_1}.dll "$S/engines/$d/"; mkdir -p "$S/engines/$d/D3D12"; cp "$BASE/engines/fast/D3D12/D3D12Core.dll" "$S/engines/$d/D3D12/"; done
cp LICENSE "$S/licences/engine/LICENSE.txt"; cp NOTICE CREDITS.md POTATO-CHANGES.md native/UPSTREAM-ATTRIBUTION.md "$S/licences/engine/"; cp "$R"/licences/* "$S/licences/parts/"
CSC "$S/Uninstall.exe"

echo "looking for anything personal"; if grep -rlaiE "Users[^a-z]{1,2}$USERNAME\b${PRIVATE:+|$PRIVATE}" "$S" "$R"; then echo "personal paths found: not packed"; exit 1; fi
mkdir -p "$O/release"
py -3 -I - "$(cygpath -w "$S")" "$(cygpath -w "$R")" "$(cygpath -w "$O")" $V <<'PY'
import sys,zipfile,pathlib
s,r,o=map(pathlib.Path,sys.argv[1:4]);v=sys.argv[4]
def pack(to,root,before='',skip=()):
    with zipfile.ZipFile(to,'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
        for p in sorted(root.rglob('*')):
            if p.is_file() and p.name not in skip: z.write(p,before+p.relative_to(root).as_posix())
pack(o/'files.zip',s)
pack(o/'release'/f'Potato-{v}-portable.zip',s,'Potato/',('Uninstall.exe',))
pack(o/'release'/f'Potato-{v}-source.zip',r,f'Potato-{v}-source/')
PY
CSC "$O/release/Potato-Setup.exe" "-res:$(cygpath -w "$O/files.zip"),files.zip"; rm "$O/files.zip"; cp "$L/setup/release-notes.md" "$O/release/RELEASE-NOTES.md"
(cd "$O/release" && sha256sum *.exe *.zip > SHA256SUMS.txt; ls -la)
