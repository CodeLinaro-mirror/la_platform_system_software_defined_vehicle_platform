# Copyright 2024 Google LLC
import copy
import dataclasses
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from conf import (
    CORE_MODULES,
    DEVICE_MODULES_FILES,
    DEVICE_SAMPLES_FILES,
    HOST_MODULES_FILES,
    HOST_SAMPLES_FILES,
    IVI_MODULES,
    AdditionalModulesConfig,
)


class TestAdditionalModuleConfig(unittest.TestCase):
    additional_module_config = {
        "device_modules": ["^sdv_ivi_(arm64|cf)$"],
        "device_samples": ["^sdv_ivi_(arm64|cf)$"],
        "host_modules": ["^sdv_ivi_(arm64|cf)$"],
        "host_samples": ["^sdv_ivi_(arm64|cf)$"],
    }

    def test_read_raises_file_not_found_exception_if_file_does_not_exist(self) -> None:
        with self.assertRaises(FileNotFoundError):
            _ = AdditionalModulesConfig.read(Path("/dev/not-existent-file"))

    def test_read_raises_json_decode_error_if_file_is_not_valid_json(self) -> None:
        with self.assertRaises(json.JSONDecodeError):
            with tempfile.NamedTemporaryFile(mode="w") as config_file:
                config_file.write("this is non json text")
                config_file.flush()

                _ = AdditionalModulesConfig.read(Path(config_file.name))

    def test_read_returns_default_value_if_file_does_not_contain_all_config_keys(self) -> None:
        for removed_key in self.additional_module_config:
            input_config = copy.deepcopy(self.additional_module_config)
            _ = input_config.pop(removed_key)
            with tempfile.NamedTemporaryFile(mode="w") as config_file:
                json_text = json.dumps(input_config)
                config_file.write(json_text)
                config_file.flush()

                actual_result = AdditionalModulesConfig.read(Path(config_file.name))
                result_dict = dataclasses.asdict(actual_result)

                self.assertDictEqual(self.additional_module_config, result_dict)

    def test_read_returns_object_based_on_provided_config(self) -> None:
        expected_result = AdditionalModulesConfig(**self.additional_module_config)
        input_config = copy.deepcopy(self.additional_module_config)
        with tempfile.NamedTemporaryFile(mode="w") as config_file:
            json_text = json.dumps(input_config)
            config_file.write(json_text)
            config_file.flush()

            actual_result = AdditionalModulesConfig.read(Path(config_file.name))
            self.assertEqual(expected_result, actual_result)


class TestModuleMappings(unittest.TestCase):
    def test_device_module_files_mapping_contains_the_expected_modules(self) -> None:
        expected_mapping = {
            "^.*$": [f"SDV_{module}_PACKAGES.txt" for module in CORE_MODULES],
            "^sdv_ivi_(arm64|cf)$": [f"SDV_{module}_PACKAGES.txt" for module in IVI_MODULES],
        }
        actual_mapping = DEVICE_MODULES_FILES
        self.assertEqual(expected_mapping, actual_mapping)

    def test_device_sample_files_mapping_contains_the_expected_modules(self) -> None:
        expected_mapping = {
            "^.*$": [f"SDV_{module}_SAMPLES_PACKAGES.txt" for module in CORE_MODULES],
            "^sdv_ivi_(arm64|cf)$": [f"SDV_{module}_SAMPLES_PACKAGES.txt" for module in IVI_MODULES],
        }
        actual_mapping = DEVICE_SAMPLES_FILES
        self.assertEqual(expected_mapping, actual_mapping)

    def test_host_module_files_mapping_contains_the_expected_modules(self) -> None:
        expected_mapping = {
            "^.*$": [f"SDV_{module}_HOST_PACKAGES.txt" for module in CORE_MODULES],
            "^sdv_ivi_(arm64|cf)$": [f"SDV_{module}_HOST_PACKAGES.txt" for module in IVI_MODULES],
        }
        actual_mapping = HOST_MODULES_FILES
        self.assertEqual(expected_mapping, actual_mapping)

    def test_host_sample_files_mapping_contains_the_expected_modules(self) -> None:
        expected_mapping = {
            "^.*$": [f"SDV_{module}_HOST_SAMPLES_PACKAGES.txt" for module in CORE_MODULES],
            "^sdv_ivi_(arm64|cf)$": [f"SDV_{module}_HOST_SAMPLES_PACKAGES.txt" for module in IVI_MODULES],
        }
        actual_mapping = HOST_SAMPLES_FILES
        self.assertEqual(expected_mapping, actual_mapping)

if __name__ == "__main__":
    unittest.main()
