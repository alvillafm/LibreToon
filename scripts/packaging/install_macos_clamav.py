"""Install the official universal ClamAV package on ephemeral macOS CI runners."""
import os
from pathlib import Path
import subprocess
import sys

import native

VERSION = "1.5.5"
PACKAGE = f"clamav-{VERSION}.macos.universal.pkg"
URL = f"https://github.com/Cisco-Talos/clamav/releases/download/clamav-{VERSION}/{PACKAGE}"
# Published release asset digest; update deliberately alongside VERSION.
SHA256 = "b69eecbfc4eba394d7ee44b07abe9d0215801c14819465876b6e5c739205fb51"


def install(prefix=Path("/usr/local/clamav")):
    if sys.platform != "darwin":
        raise RuntimeError("Official macOS ClamAV installer requires macOS")
    directory = Path(os.environ["RUNNER_TEMP"]) / "libretoon-ci-tools"
    directory.mkdir(parents=True, exist_ok=True)
    package = directory / PACKAGE
    print(f"Downloading official {PACKAGE} and verifying SHA-256", flush=True)
    native.download(URL, package, SHA256)
    print("Installing verified ClamAV package", flush=True)
    subprocess.run(["sudo", "-n", "/usr/sbin/installer", "-pkg", str(package), "-target", "/"],
                   check=True, timeout=180)
    tools = [(prefix / "bin", "clamscan"), (prefix / "bin", "freshclam")]
    # Official installations may put the updater in sbin.
    if not (prefix / "bin/freshclam").is_file():
        tools[1] = (prefix / "sbin", "freshclam")
    # Even --version parses freshclam.conf. The official package intentionally
    # ships no active configuration; never depend on Homebrew/global settings.
    database = directory / "version-check-database"
    database.mkdir(exist_ok=True)
    config = directory / "freshclam-version.conf"
    config.write_text(f'DatabaseDirectory "{database}"\nDatabaseMirror database.clamav.net\nForeground yes\n', encoding="utf-8")
    for folder, name in tools:
        binary = folder / name
        if not binary.is_file():
            raise RuntimeError(f"ClamAV installation did not provide {binary}")
        arguments = [str(binary)]
        if name == "freshclam":
            arguments.append(f"--config-file={config}")
        subprocess.run([*arguments, "--version"], check=True, timeout=30)
    with open(os.environ["GITHUB_PATH"], "a", encoding="utf-8") as output:
        output.write(f"{prefix / 'bin'}\n{prefix / 'sbin'}\n")
    print(f"Installed checksum-verified official ClamAV {VERSION} (Intel + Apple Silicon)", flush=True)


if __name__ == "__main__":
    install()
