# Copyright (C) 2026 The Android Open Source Project
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

import copy
import dataclasses
import json
import tempfile
import unittest
from pathlib import Path

from conf import (
    CORE_MODULES,
    IVI_MODULES,
    AdditionalModulesConfig,
    ModuleFiles,
)

IVI_TARGET_REGEX = "^.*_ivi_(arm64|cf)$"

class TestAdditionalModuleConfig(unittest.TestCase):

    additional_module_config = {
        "device_modules": {IVI_TARGET_REGEX: ["module1", "module2", "module3"]},
        "device_samples": {IVI_TARGET_REGEX: ["module1", "module2", "module3"]},
        "host_modules": {IVI_TARGET_REGEX: ["module1", "module2", "module3"]},
        "host_samples": {IVI_TARGET_REGEX: ["module1", "module2", "module3"]},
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

    def test_read_returns_default_value_if_file_does_not_contain_all_config_keys(
        self,
    ) -> None:
        for removed_key in self.additional_module_config:
            input_config = copy.deepcopy(self.additional_module_config)
            _ = input_config.pop(removed_key)
            with tempfile.NamedTemporaryFile(mode="w") as config_file:
                json_text = json.dumps(input_config)
                config_file.write(json_text)
                config_file.flush()

                actual_result = AdditionalModulesConfig.read(Path(config_file.name))
                result_dict = dataclasses.asdict(actual_result)

                expected_result = copy.deepcopy(self.additional_module_config)
                expected_result[removed_key] = {}

                self.assertDictEqual(expected_result, result_dict)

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
    def setUp(self):
        self.override_regex = r"^fantasy_device$"
        self.modules = ModuleFiles(override_modules=AdditionalModulesConfig())
        self.modules_with_override = ModuleFiles(
            override_modules=AdditionalModulesConfig(
                device_modules={self.override_regex: ["fantasy_module"]},
                device_samples={self.override_regex: ["fantasy_module"]},
                host_modules={self.override_regex: ["fantasy_module"]},
                host_samples={self.override_regex: ["fantasy_module"]},
            )
        )

    def test_device_module_files_mapping_contains_the_expected_modules(self) -> None:
        expected_mapping = {
            "^.*$": [f"SDV_{module}_PACKAGES.txt" for module in CORE_MODULES],
            IVI_TARGET_REGEX: [
                f"SDV_{module}_PACKAGES.txt" for module in IVI_MODULES
            ],
        }
        actual_mapping = self.modules.device_modules_files
        self.assertDictEqual(expected_mapping, actual_mapping)

    def test_device_module_files_mapping_contains_the_modules_and_overrides(
        self,
    ) -> None:
        expected_mapping = {
            "^.*$": [f"SDV_{module}_PACKAGES.txt" for module in CORE_MODULES],
            IVI_TARGET_REGEX: [
                f"SDV_{module}_PACKAGES.txt" for module in IVI_MODULES
            ],
            self.override_regex: ["fantasy_module"],
        }
        actual_mapping = self.modules_with_override.device_modules_files
        self.assertDictEqual(expected_mapping, actual_mapping)

    def test_device_sample_files_mapping_contains_the_expected_modules(self) -> None:
        expected_mapping = {
            "^.*$": [f"SDV_{module}_SAMPLES_PACKAGES.txt" for module in CORE_MODULES],
            IVI_TARGET_REGEX: [
                f"SDV_{module}_SAMPLES_PACKAGES.txt" for module in IVI_MODULES
            ],
        }
        actual_mapping = self.modules.device_samples_files
        self.assertDictEqual(expected_mapping, actual_mapping)

    def test_device_sample_files_mapping_contains_the_modules_and_overrides(
        self,
    ) -> None:
        expected_mapping = {
            "^.*$": [f"SDV_{module}_SAMPLES_PACKAGES.txt" for module in CORE_MODULES],
            IVI_TARGET_REGEX: [
                f"SDV_{module}_SAMPLES_PACKAGES.txt" for module in IVI_MODULES
            ],
            self.override_regex: ["fantasy_module"],
        }
        actual_mapping = self.modules_with_override.device_samples_files
        self.assertDictEqual(expected_mapping, actual_mapping)

    def test_host_module_files_mapping_contains_the_expected_modules(self) -> None:
        expected_mapping = {
            "^.*$": [f"SDV_{module}_HOST_PACKAGES.txt" for module in CORE_MODULES],
            IVI_TARGET_REGEX: [
                f"SDV_{module}_HOST_PACKAGES.txt" for module in IVI_MODULES
            ],
        }
        actual_mapping = self.modules.host_modules_files
        self.assertDictEqual(expected_mapping, actual_mapping)

    def test_host_module_files_mapping_contains_the_modules_and_overrides(self) -> None:
        expected_mapping = {
            "^.*$": [f"SDV_{module}_HOST_PACKAGES.txt" for module in CORE_MODULES],
            IVI_TARGET_REGEX: [
                f"SDV_{module}_HOST_PACKAGES.txt" for module in IVI_MODULES
            ],
            self.override_regex: ["fantasy_module"],
        }
        actual_mapping = self.modules_with_override.host_modules_files
        self.assertDictEqual(expected_mapping, actual_mapping)

    def test_host_sample_files_mapping_contains_the_expected_modules(self) -> None:
        expected_mapping = {
            "^.*$": [
                f"SDV_{module}_HOST_SAMPLES_PACKAGES.txt" for module in CORE_MODULES
            ],
            IVI_TARGET_REGEX: [
                f"SDV_{module}_HOST_SAMPLES_PACKAGES.txt" for module in IVI_MODULES
            ],
        }
        actual_mapping = self.modules.host_samples_files
        self.assertDictEqual(expected_mapping, actual_mapping)

    def test_host_sample_files_mapping_contains_the_modules_and_overrides(self) -> None:
        expected_mapping = {
            "^.*$": [
                f"SDV_{module}_HOST_SAMPLES_PACKAGES.txt" for module in CORE_MODULES
            ],
            IVI_TARGET_REGEX: [
                f"SDV_{module}_HOST_SAMPLES_PACKAGES.txt" for module in IVI_MODULES
            ],
            self.override_regex: ["fantasy_module"],
        }
        actual_mapping = self.modules_with_override.host_samples_files
        self.assertDictEqual(expected_mapping, actual_mapping)

    def test_host_sample_files_mapping_allows_the_override_of_ivi_target(self) -> None:
        modules_with_override = ModuleFiles(
            override_modules=AdditionalModulesConfig(
                host_samples={
                    IVI_TARGET_REGEX: ["fantasy_module"],
                },
            )
        )
        expected_mapping = {
            "^.*$": [
                f"SDV_{module}_HOST_SAMPLES_PACKAGES.txt" for module in CORE_MODULES
            ],
            IVI_TARGET_REGEX: ["fantasy_module"],
        }
        actual_mapping = modules_with_override.host_samples_files
        self.assertDictEqual(expected_mapping, actual_mapping)


if __name__ == "__main__":
    unittest.main()
