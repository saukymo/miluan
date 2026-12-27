"""Create the signed update manifest with the standard library and OpenSSL 3+."""
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def encode(value):
    return json.dumps(value, separators=(",", ":")).encode()


def main():
    version = re.search(r'^version = "(\d+\.\d+\.\d+)"$', Path("Cargo.toml").read_text(), re.M)
    if not version or len(sys.argv) != 3 or sys.argv[1] != "v" + version[1]:
        sys.exit("Expected a stable tag matching Cargo.toml and an artifact directory")
    dist = Path(sys.argv[2])
    assets = {}
    checksums = []
    for platform, name in (("windows", "Miluan.exe"), ("macos", "Miluan-macOS-arm64.zip")):
        path = dist / name
        size = path.stat().st_size
        if not 0 < size < 128 * 1024 * 1024:
            sys.exit(f"Invalid file size for {name}")
        sha256 = hashlib.sha256(path.read_bytes()).hexdigest()
        assets[platform] = {"name": name, "size": size, "sha256": sha256}
        checksums.append(f"{sha256}  {name}\n")
    payload = encode({"application": "saukymo/miluan", "version": version[1], **assets})

    # Do not put the private key on the command line or in the artifact directory.
    key = os.environ.pop("MILUAN_UPDATE_KEY", "").encode()
    if not key:
        key = (Path.home() / ".config/miluan/release-ed25519.pem").read_bytes()
    openssl = os.environ.get("OPENSSL", "openssl")
    public = subprocess.check_output([openssl, "pkey", "-pubout", "-outform", "DER"], input=key)
    ed25519_header = bytes.fromhex("302a300506032b6570032100")
    if public != ed25519_header + Path("data/update-public.keybin").read_bytes():
        sys.exit("Signing key does not match the application")

    with tempfile.TemporaryDirectory() as tmp:
        message = Path(tmp) / "payload"
        message.write_bytes(payload)
        signature = subprocess.check_output(
            [openssl, "pkeyutl", "-sign", "-rawin", "-inkey", "/dev/stdin", "-in", message],
            input=key,
        )
        sig = Path(tmp) / "signature"
        sig.write_bytes(signature)
        subprocess.run(
            [openssl, "pkeyutl", "-verify", "-pubin", "-keyform", "DER", "-inkey", "/dev/stdin",
             "-rawin", "-in", message, "-sigfile", sig],
            input=public, check=True,
        )
    signed = {"payload": payload.decode(), "signature": base64.b64encode(signature).decode()}
    (dist / "update.json").write_bytes(encode(signed) + b"\n")
    (dist / "SHA256SUMS.txt").write_text("".join(checksums))


if __name__ == "__main__":
    main()
