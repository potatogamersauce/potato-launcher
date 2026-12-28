#!/bin/bash
# Builds Potato.exe with the C# compiler of the .NET 8 SDK against the .NET Framework that Windows includes.
# Usage: build.sh [output.exe] [exe|winexe]; MORE: more compiler options
cd "$(dirname "$0")"; W='C:\Windows\Microsoft.NET\Framework64\v4.0.30319'; O="${1:-../Potato.exe}"; R=()
for d in mscorlib System System.Core System.Xml System.Xaml System.Drawing System.Windows.Forms System.Web.Extensions System.Management System.IO.Compression System.IO.Compression.FileSystem Microsoft.CSharp 'WPF\WindowsBase' 'WPF\PresentationCore' 'WPF\PresentationFramework' 'WPF\UIAutomationProvider' 'WPF\UIAutomationTypes'; do R+=("-r:$W\\$d.dll"); done
exec dotnet "$(cygpath -w "$(ls -d /c/Program\ Files/dotnet/sdk/8.*/Roslyn/bincore/csc.dll | tail -1)")" -nologo -noconfig -nostdlib+ -langversion:latest -warn:3 -optimize+ -platform:x64 -target:"${2:-winexe}" -win32icon:potato.ico \
 -res:catalog.json,catalog.json -res:potato.png,potato.png -res:dusk.jpg,dusk.jpg -res:ui/theme.xaml,theme.xaml -res:ui/main.xaml,main.xaml "${R[@]}" -out:"$(cygpath -w "$O")" Potato.cs Core.cs Runner.cs Native.cs Launcher.cs Hardware.cs Parts.cs Updates.cs Files.cs Keys.cs Plugins.cs Makers.cs $MORE
