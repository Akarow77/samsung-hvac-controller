"""Validate rendered profiles with throwaway secrets. Run inside the ESPHome venv."""
import base64
import os
import re
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class OfficeProfiles(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.work = Path(tmp.name)
        for filename in (
            "common.yaml", "board.yaml", "discovery.yaml", "control.yaml",
            "carrier-board.yaml", "carrier-discovery.yaml", "carrier-control.yaml",
        ):
            shutil.copy2(ROOT / filename, self.work)
        shutil.copytree(ROOT / "profiles", self.work / "profiles")
        (self.work / "components").symlink_to(ROOT / "components", target_is_directory=True)

    def render(self, profile, first, second):
        secrets = (ROOT / "secrets.example.yaml").read_text()
        for src, dst in {
            "UNMAPPED_A": first,
            "UNMAPPED_B": second,
            "GENERATE_A_BASE64_32_BYTE_KEY": base64.b64encode(os.urandom(32)).decode(),
        }.items():
            secrets = secrets.replace(src, dst)
        (self.work / "secrets.yaml").write_text(secrets)
        return subprocess.run(
            ["esphome", "config", profile + ".yaml"],
            cwd=self.work, capture_output=True, text=True,
        )

    def section(self, rendered, name):
        match = re.search(rf"^{name}:\n((?:[ \t].*\n)+)", rendered, re.MULTILINE)
        self.assertIsNotNone(match, name)
        return match.group(1)

    def test_discovery_has_no_tx_or_mapped_devices(self):
        for profile, board in [("discovery", "m5stack-atom"), ("carrier-discovery", "esp32dev")]:
            with self.subTest(profile=profile):
                result = self.render(profile, "UNMAPPED_A", "UNMAPPED_B")
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertIn(f"board: {board}", self.section(result.stdout, "esp32"))
                uart = self.section(result.stdout, "uart")
                self.assertRegex(uart, r"rx_pin:\s+number: 22\b")
                self.assertNotIn("tx_pin:", uart)
                self.assertNotIn("flow_control_pin:", uart)
                self.assertNotRegex(result.stdout, r"(?m)^output:")
                self.assertIn("devices: []", self.section(result.stdout, "samsung_ac"))

    def test_carrier_half_duplex(self):
        result = self.render("carrier-control", "20.00.00", "20.00.01")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("board: esp32dev", self.section(result.stdout, "esp32"))
        self.assert_mode_selects(result.stdout, "20.00.00", "20.00.01")
        uart = self.section(result.stdout, "uart")
        for pin, number in (("tx_pin", 19), ("rx_pin", 22), ("flow_control_pin", 23)):
            self.assertRegex(uart, rf"{pin}:\s+number: {number}\b")
        self.assertRegex(self.section(result.stdout, "output"), r"id: tx_arm\s+pin:\s+number: 21\b")
        startup, shutdown = self.section(result.stdout, "esphome").split("on_shutdown:")
        self.assertIn("id(wire_mode)", startup)
        self.assertIn("!id(hvac_bus).is_failed()", startup)
        self.assertRegex(startup, r"output.turn_on:\s+id: tx_arm")
        self.assertRegex(shutdown, r"output.turn_off:\s+id: tx_arm")
        ota = self.section(result.stdout, "ota")
        self.assertIn("encryption:", ota)
        self.assertRegex(ota, r"on_begin:\s+- then:\s+- output.turn_off:\s+id: tx_arm")
        self.assertIn("id(office_bus).inhibit_transmission()", ota)
        self.assertNotIn("output.turn_on", ota)

    def assert_mode_selects(self, rendered, first, second):
        devices = self.section(rendered, "samsung_ac")
        mode_names = {}
        for device in re.split(r"(?m)^    - address: ", devices)[1:]:
            address, settings = device.split("\n", 1)
            match = re.search(r"(?m)^      mode:\n        name: (.+)$", settings)
            self.assertIsNotNone(match, address)
            mode_names[address.strip("'\"")] = match.group(1)
        self.assertEqual(mode_names, {first: "실내기 A 운전 모드", second: "실내기 B 운전 모드"})

    def test_control_addresses(self):
        for a, b, valid in [
            ("20.00.00", "20.00.0A", True), ("00", "01", True),
            ("20.00.0a", "20.00.0A", False), ("00", "20.00.01", False),
            ("10.00.00", "20.00.00", False), ("00", "c8", False),
            ("UNMAPPED_A", "UNMAPPED_B", False),
        ]:
            with self.subTest(a=a, b=b):
                result = self.render("control", a, b)
                self.assertEqual(result.returncode == 0, valid)
                if valid:
                    self.assert_mode_selects(result.stdout, a.lower(), b.lower())
                    uart = self.section(result.stdout, "uart")
                    self.assertIn("tx_pin:", uart)
                    self.assertNotIn("flow_control_pin:", uart)
                    self.assertNotRegex(result.stdout, r"(?m)^output:")


if __name__ == "__main__":
    unittest.main()
