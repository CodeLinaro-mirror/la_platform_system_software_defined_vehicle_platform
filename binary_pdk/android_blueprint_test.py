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

from pathlib import Path
import tempfile
import unittest

from android_blueprint import module_names_from_android_bp

# random example from go/soong-overview#parse
ONE_MODULE_EXAMPLE = """
module_type {
    name: "get_clang_version_test",
    srcs: ["a.txt"],
    use_feature_x: false,
    flags: ["-use_flag_a"]
    feature_y: {
       flag: "-extra_y",
    },
}
"""

MODULE_TEMPLATE = """
{} {{
    name: "{}",
}}
"""


class TestAndroidBPParsing(unittest.TestCase):
    def test_module_names_from_android_bp_returns_one_name_from_properly_formatted_android_bp_file(self) -> None:
        expected_names = ["get_clang_version_test"]

        tmpfile = tempfile.NamedTemporaryFile(delete_on_close=False)
        tmpfile.write(ONE_MODULE_EXAMPLE.encode("utf8"))
        tmpfile.close()
        tmp_file_path = Path(tmpfile.name)
        actual_names = module_names_from_android_bp(tmp_file_path)
        tmp_file_path.unlink()

        self.assertListEqual(actual_names, expected_names)

    def test_module_names_from_android_bp_returns_multiple_names_from_properly_formatted_android_bp_file(self) -> None:
        expected_names = ["get_clang_version_test"]

        tmpfile = tempfile.NamedTemporaryFile(delete_on_close=False)
        module_names = ["filegroup", "rust_protobuf", "rust_defaults", "rust_library", "rust_test"]
        for module_name in module_names:
            tmpfile.writelines([MODULE_TEMPLATE.format(module_name, module_name).encode("utf8")])
        tmpfile.close()
        tmp_file_path = Path(tmpfile.name)
        actual_names = module_names_from_android_bp(tmp_file_path)
        tmp_file_path.unlink()

        self.assertListEqual(actual_names, module_names)

    def test_module_names_from_android_bp_returns_does_no_catch_crate_name_android_bp_file(self) -> None:
        expected_names = ["get_clang_version_test"]
        CRATE_NAME_EXAMPLE = """
rust_library {
    name: "get_clang_version_test",
    srcs: ["a.txt"],
    crate_name: "super-library",
}
"""
        tmpfile = tempfile.NamedTemporaryFile(delete_on_close=False)
        tmpfile.write(CRATE_NAME_EXAMPLE.encode("utf8"))
        tmpfile.close()
        tmp_file_path = Path(tmpfile.name)
        actual_names = module_names_from_android_bp(tmp_file_path)
        tmp_file_path.unlink()

        self.assertListEqual(actual_names, expected_names)
if __name__ == "__main__":
    unittest.main()
