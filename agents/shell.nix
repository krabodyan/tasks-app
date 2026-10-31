{pkgs ? import <nixpkgs> {}}:
pkgs.mkShell {
  buildInputs = [
    (pkgs.python3.withPackages
      (ps: [
        ps.httpx
        ps.pydantic
        ps.python-dotenv
        ps.openai
        ps.mcp
        ps.uvicorn
        ps.a2a-sdk
      ]))
  ];
}
