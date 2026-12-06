import ctypes
from ctypes import wintypes
import os
from pathlib import Path
import subprocess
import sys

class Blob(ctypes.Structure):
    _fields_ = [("size", wintypes.DWORD), ("data", ctypes.POINTER(ctypes.c_ubyte))]

def credentials():
    env = os.environ.copy()
    if env.get("TAURI_SIGNING_PRIVATE_KEY"):
        return env
    if os.name != "nt":
        raise RuntimeError("Signing credentials are required")
    root = Path(os.environ["LOCALAPPDATA"]) / "CylearnSigning"
    protected = (root / "password.dpapi").read_bytes()
    buffer = ctypes.create_string_buffer(protected)
    source = Blob(len(protected), ctypes.cast(buffer, ctypes.POINTER(ctypes.c_ubyte)))
    result = Blob()
    if not ctypes.windll.crypt32.CryptUnprotectData(ctypes.byref(source), None, None, None, None, 1, ctypes.byref(result)):
        raise ctypes.WinError()
    try:
        env["TAURI_SIGNING_PRIVATE_KEY_PASSWORD"] = ctypes.string_at(result.data, result.size).decode()
    finally:
        ctypes.windll.kernel32.LocalFree(result.data)
    env["TAURI_SIGNING_PRIVATE_KEY"] = (root / "updater.key").read_text(encoding="utf-8").strip()
    return env

if __name__ == "__main__":
    env = credentials()
    command = ["node", "node_modules/@tauri-apps/cli/tauri.js"]
    if sys.argv[1] == "build":
        command += ["build", *sys.argv[2:]]
    else:
        command += ["signer", "sign", "--app-version", sys.argv[2], sys.argv[1]]
    result = subprocess.run(command, env=env)
    sys.exit(result.returncode)
