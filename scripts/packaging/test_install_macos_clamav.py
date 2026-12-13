"""Exercise installer verification/order without network or system installation."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import install_macos_clamav as installer


class InstallerTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.prefix = self.root / "clamav"
        (self.prefix / "bin").mkdir(parents=True)
        (self.prefix / "bin/clamscan").touch()
        (self.prefix / "bin/freshclam").touch()
        self.path_file = self.root / "github-path"
        self.env = patch.dict(os.environ, RUNNER_TEMP=str(self.root), GITHUB_PATH=str(self.path_file))
        self.env.start()
        self.addCleanup(self.env.stop)

    def run_install(self):
        with patch.object(installer.sys, "platform", "darwin"):
            installer.install(self.prefix)

    @patch.object(installer.subprocess, "run")
    @patch.object(installer.native, "download")
    def test_verified_package_installs_and_registers_both_binary_paths(self, download, run):
        self.run_install()
        download.assert_called_once_with(installer.URL, self.root / "libretoon-ci-tools" / installer.PACKAGE, installer.SHA256)
        self.assertEqual(run.call_args_list[0].args[0][:3], ["sudo", "-n", "/usr/sbin/installer"])
        self.assertEqual([c.kwargs["timeout"] for c in run.call_args_list], [180, 30, 30])
        self.assertTrue(all(c.kwargs["check"] for c in run.call_args_list))
        self.assertEqual(self.path_file.read_text().splitlines(), [str(self.prefix / "bin"), str(self.prefix / "sbin")])

    @patch.object(installer.subprocess, "run")
    @patch.object(installer.native, "download", side_effect=RuntimeError("checksum mismatch"))
    def test_checksum_failure_never_invokes_system_installer(self, download, run):
        with self.assertRaisesRegex(RuntimeError, "checksum"):
            self.run_install()
        run.assert_not_called()
        self.assertFalse(self.path_file.exists())

    @patch.object(installer.subprocess, "run", side_effect=subprocess.CalledProcessError(1, "installer"))
    @patch.object(installer.native, "download")
    def test_failed_installation_does_not_publish_tool_paths(self, download, run):
        with self.assertRaises(subprocess.CalledProcessError):
            self.run_install()
        self.assertFalse(self.path_file.exists())

    @patch.object(installer.subprocess, "run")
    @patch.object(installer.native, "download")
    def test_missing_updater_is_a_hard_failure(self, download, run):
        (self.prefix / "bin/freshclam").unlink()
        with self.assertRaisesRegex(RuntimeError, "freshclam"):
            self.run_install()
        self.assertFalse(self.path_file.exists())

    @patch.object(installer.subprocess, "run")
    @patch.object(installer.native, "download")
    def test_sbin_updater_is_supported(self, download, run):
        (self.prefix / "bin/freshclam").unlink()
        (self.prefix / "sbin").mkdir()
        (self.prefix / "sbin/freshclam").touch()
        self.run_install()
        self.assertEqual(run.call_args_list[-1].args[0][0], str(self.prefix / "sbin/freshclam"))

    @patch.object(installer.native, "download")
    def test_updater_version_has_explicit_existing_configuration(self, download):
        def run(arguments, **kwargs):
            if arguments[0].endswith("freshclam"):
                config_arg = next((a for a in arguments if a.startswith("--config-file=")), None)
                self.assertIsNotNone(config_arg, "freshclam --version needs a configuration")
                config = Path(config_arg.split("=", 1)[1])
                self.assertTrue(config.is_file())
                self.assertIn("DatabaseMirror database.clamav.net", config.read_text())
                self.assertTrue((config.parent / "version-check-database").is_dir())
                self.assertIn("--version", arguments)
                self.assertNotIn("--stdout", arguments)
            return subprocess.CompletedProcess(arguments, 0)
        with patch.object(installer.subprocess, "run", side_effect=run):
            self.run_install()

    @patch.object(installer.subprocess, "run")
    @patch.object(installer.native, "download")
    def test_failed_version_check_does_not_publish_tool_paths(self, download, run):
        run.side_effect = [subprocess.CompletedProcess([], 0), subprocess.CompletedProcess([], 0), subprocess.CalledProcessError(2, "freshclam")]
        with self.assertRaises(subprocess.CalledProcessError):
            self.run_install()
        self.assertFalse(self.path_file.exists())

    @patch.object(installer.native, "download")
    def test_non_macos_host_does_not_download_or_install(self, download):
        with patch.object(installer.sys, "platform", "win32"):
            with self.assertRaisesRegex(RuntimeError, "requires macOS"):
                installer.install(self.prefix)
        download.assert_not_called()


if __name__ == "__main__":
    unittest.main()
