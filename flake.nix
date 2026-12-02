{
  description = "The meta signal contract for Orchestrate.";
  inputs.base.url = "github:LiGoldragon/build-base?rev=8a8678435a6b2c1f7673e8bea51e4c68c5843b98";
  outputs = { self, base }: base.lib.workspaceOutputs { cargoNix = ./Cargo.nix; };
}
