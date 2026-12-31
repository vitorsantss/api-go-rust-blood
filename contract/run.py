import os
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APIS = {
    "go": (["go", "build", "-o", "api", "./cmd/api"], "api"),
    "rust": (["cargo", "build", "--release"], "target/release/api"),
    "blood": (["blood", "build", "--release", "-o", "api"], "api"),
    "haskell": (
        ["cabal", "install", "exe:api", "--installdir=.", "--install-method=copy", "--overwrite-policy=always"],
        "api",
    ),
}


def free_port():
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def wait_until_ready(process, port):
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"server exited with code {process.returncode}")
        try:
            socket.create_connection(("127.0.0.1", port), timeout=1).close()
            return
        except OSError:
            time.sleep(0.05)
    raise TimeoutError("server did not start in 10 s")


def check(name):
    build, binary = APIS[name]
    folder = ROOT / f"{name}-api"
    subprocess.run(build, cwd=folder, check=True)
    port = free_port()
    with tempfile.TemporaryDirectory() as data:
        env = os.environ | {"PORT": str(port), "DATABASE_PATH": f"{data}/users.db"}
        server = subprocess.Popen([folder / binary], cwd=data, env=env)
        try:
            wait_until_ready(server, port)
            suite = [sys.executable, str(ROOT / "contract/test_contract.py")]
            return subprocess.run(suite, env=os.environ | {"BASE_URL": f"http://127.0.0.1:{port}"}).returncode == 0
        finally:
            server.terminate()
            server.wait()


def main():
    names = sys.argv[1:] or list(APIS)
    unknown = set(names) - set(APIS)
    if unknown:
        sys.exit(f"unknown API: {', '.join(sorted(unknown))}. Use: {', '.join(APIS)}")
    results = {}
    for name in names:
        print(f"\n== {name}", flush=True)
        results[name] = check(name)
    print()
    for name, passed in results.items():
        print(f"{name}: {'ok' if passed else 'FAILED'}")
    sys.exit(not all(results.values()))


if __name__ == "__main__":
    main()
