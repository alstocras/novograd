{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  nativeBuildInputs = [
    pkgs.zig
    pkgs.pkgsCross.mingwW64.buildPackages.gcc
  ];

  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "x86_64-w64-mingw32-gcc";
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${pkgs.pkgsCross.mingwW64.windows.pthreads}/lib";

  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
    pkgs.libX11
    pkgs.libXi
    pkgs.libXcursor
    pkgs.libGL
  ];
}
