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

import json
import tempfile
import unittest
from pathlib import Path

from binary_pdk_file_report import (
    BinaryPDKJsonFileReport,
    BinaryPDKTextFileReport,
    FileEntry,
)


class TestBinaryPDKJsonFileReport(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp_file = tempfile.NamedTemporaryFile()
        self.tmp_file_path = Path(self.tmp_file.name)
        self.report = BinaryPDKJsonFileReport(
            self.tmp_file_path, Path("/a/b"), Path("/c/d")
        )
        super().setUp()

    def tearDown(self) -> None:
        self.tmp_file.close()
        return super().tearDown()

    def test_it_records_a_copied_file_in_the_report(self) -> None:
        input_data = {
            "source_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("/a/b/source_source_file"),
                        Path("/c/d/source_destination_file"),
                    )
                ]
            },
            "binary_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("/a/b/binary_source_file"),
                        Path("/c/d/binary_destination_file"),
                    )
                ]
            },
        }

        self.report.generate_report(
            copied_source_files=input_data["source_copied_entries"].items(),
            copied_binary_files=input_data["binary_copied_entries"].items(),
        )
        actual_entries = json.load(self.tmp_file)

        expected_entries = {
            "source_copied_entries": {
                "system/software": [
                    {
                        "source_file_path": "source_source_file",
                        "destination_file_path": "source_destination_file",
                    }
                ]
            },
            "binary_copied_entries": {
                "system/software": [
                    {
                        "source_file_path": "binary_source_file",
                        "destination_file_path": "binary_destination_file",
                    }
                ]
            },
        }

        self.assertDictEqual(expected_entries, actual_entries)

    def test_a_relative_file_path_is_also_reported_relatively(self) -> None:
        input_data = {
            "source_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("ab/source_source_file"),
                        Path("ab/source_destination_file"),
                    )
                ]
            },
            "binary_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("ab/binary_source_file"),
                        Path("ab/binary_destination_file"),
                    )
                ]
            },
        }

        self.report.generate_report(
            copied_source_files=input_data["source_copied_entries"].items(),
            copied_binary_files=input_data["binary_copied_entries"].items(),
        )
        actual_entries = json.load(self.tmp_file)

        expected_entries = {
            "source_copied_entries": {
                "system/software": [
                    {
                        "source_file_path": "ab/source_source_file",
                        "destination_file_path": "ab/source_destination_file",
                    }
                ]
            },
            "binary_copied_entries": {
                "system/software": [
                    {
                        "source_file_path": "ab/binary_source_file",
                        "destination_file_path": "ab/binary_destination_file",
                    }
                ]
            },
        }

        self.assertDictEqual(expected_entries, actual_entries)

    def test_if_a_file_is_copied_twice_it_is_reported_twice(self) -> None:
        input_data = {
            "source_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("/a/b/source_source_file"),
                        Path("/c/d/source_destination_file"),
                    ),
                    FileEntry(
                        Path("/a/b/source_source_file"),
                        Path("/c/d/source_destination_file"),
                    ),
                ]
            },
            "binary_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("/a/b/binary_source_file"),
                        Path("/c/d/binary_destination_file"),
                    ),
                    FileEntry(
                        Path("/a/b/binary_source_file"),
                        Path("/c/d/binary_destination_file"),
                    ),
                ]
            },
        }
        self.report.generate_report(
            copied_source_files=input_data["source_copied_entries"].items(),
            copied_binary_files=input_data["binary_copied_entries"].items(),
        )
        actual_entries = json.load(self.tmp_file)

        expected_entries = {
            "source_copied_entries": {
                "system/software": [
                    {
                        "source_file_path": "source_source_file",
                        "destination_file_path": "source_destination_file",
                    },
                    {
                        "source_file_path": "source_source_file",
                        "destination_file_path": "source_destination_file",
                    },
                ]
            },
            "binary_copied_entries": {
                "system/software": [
                    {
                        "source_file_path": "binary_source_file",
                        "destination_file_path": "binary_destination_file",
                    },
                    {
                        "source_file_path": "binary_source_file",
                        "destination_file_path": "binary_destination_file",
                    },
                ]
            },
        }

        self.assertDictEqual(expected_entries, actual_entries)

    def test_no_copied_files_create_empty_report(self) -> None:
        input_data = {
            "source_copied_entries": {},
            "binary_copied_entries": {},
        }
        self.report.generate_report(
            copied_source_files=input_data["source_copied_entries"].items(),
            copied_binary_files=input_data["binary_copied_entries"].items(),
        )
        actual_entries = json.load(self.tmp_file)

        expected_entries = {
            "source_copied_entries": {},
            "binary_copied_entries": {},
        }

        self.assertDictEqual(expected_entries, actual_entries)

    def test_if_file_does_not_share_root_the_full_path_is_reported(self) -> None:
        input_data = {
            "source_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("/a/b/source_source_file"),
                        Path("/e/f/source_destination_file"),
                    ),
                ]
            },
            "binary_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("/a/b/binary_source_file"),
                        Path("/e/f/binary_destination_file"),
                    ),
                ]
            },
        }
        self.report.generate_report(
            copied_source_files=input_data["source_copied_entries"].items(),
            copied_binary_files=input_data["binary_copied_entries"].items(),
        )
        actual_entries = json.load(self.tmp_file)

        expected_entries = {
            "source_copied_entries": {
                "system/software": [
                    {
                        "source_file_path": "source_source_file",
                        "destination_file_path": "/e/f/source_destination_file",
                    },
                ]
            },
            "binary_copied_entries": {
                "system/software": [
                    {
                        "source_file_path": "binary_source_file",
                        "destination_file_path": "/e/f/binary_destination_file",
                    }
                ]
            },
        }

        self.assertDictEqual(expected_entries, actual_entries)


class TestBinaryPDKTextFileReport(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp_file = tempfile.NamedTemporaryFile()
        self.tmp_file_path = Path(self.tmp_file.name)
        self.report = BinaryPDKTextFileReport(
            self.tmp_file_path, Path("/a/b"), Path("/c/d")
        )
        super().setUp()

    def tearDown(self) -> None:
        self.tmp_file.close()
        return super().tearDown()

    def test_it_records_a_copied_file_in_the_report(self) -> None:
        input_data = {
            "source_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("/a/b/source_source_file"),
                        Path("/c/d/source_destination_file"),
                    )
                ]
            },
            "binary_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("/a/b/binary_source_file"),
                        Path("/c/d/binary_destination_file"),
                    )
                ]
            },
        }

        expected_output = "\n".join(
            [
                "Copied Source Files",
                "\tsystem/software:",
                "\t\tsource_source_file -> source_destination_file",
                "Copied Binary Files",
                "\tsystem/software:",
                "\t\tbinary_source_file -> binary_destination_file",
                "",
            ]
        )

        self.report.generate_report(
            copied_source_files=input_data["source_copied_entries"].items(),
            copied_binary_files=input_data["binary_copied_entries"].items(),
        )
        actual_output = self.tmp_file_path.read_text()
        self.assertEqual(expected_output, actual_output)

    def test_a_relative_file_path_is_also_reported_relatively(self) -> None:
        input_data = {
            "source_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("ab/source_source_file"),
                        Path("ab/source_destination_file"),
                    )
                ]
            },
            "binary_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("ab/binary_source_file"),
                        Path("ab/binary_destination_file"),
                    )
                ]
            },
        }

        expected_output = "\n".join(
            [
                "Copied Source Files",
                "\tsystem/software:",
                "\t\tab/source_source_file -> ab/source_destination_file",
                "Copied Binary Files",
                "\tsystem/software:",
                "\t\tab/binary_source_file -> ab/binary_destination_file",
                "",
            ]
        )

        self.report.generate_report(
            copied_source_files=input_data["source_copied_entries"].items(),
            copied_binary_files=input_data["binary_copied_entries"].items(),
        )
        actual_output = self.tmp_file_path.read_text()
        self.assertEqual(expected_output, actual_output)

    def test_if_a_file_is_copied_twice_it_is_reported_twice(self) -> None:
        input_data = {
            "source_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("/a/b/source_source_file"),
                        Path("/c/d/source_destination_file"),
                    ),
                    FileEntry(
                        Path("/a/b/source_source_file"),
                        Path("/c/d/source_destination_file"),
                    ),
                ]
            },
            "binary_copied_entries": {},
        }

        expected_output = "\n".join(
            [
                "Copied Source Files",
                "\tsystem/software:",
                "\t\tsource_source_file -> source_destination_file",
                "\t\tsource_source_file -> source_destination_file",
                "Copied Binary Files",
                "",
            ]
        )

        self.report.generate_report(
            copied_source_files=input_data["source_copied_entries"].items(),
            copied_binary_files=input_data["binary_copied_entries"].items(),
        )
        actual_output = self.tmp_file_path.read_text()
        self.assertEqual(expected_output, actual_output)

    def test_no_copied_files_create_empty_report(self) -> None:
        input_data = {
            "source_copied_entries": {},
            "binary_copied_entries": {},
        }

        expected_output = "\n".join(
            [
                "Copied Source Files",
                "Copied Binary Files",
                "",
            ]
        )

        self.report.generate_report(
            copied_source_files=input_data["source_copied_entries"].items(),
            copied_binary_files=input_data["binary_copied_entries"].items(),
        )
        actual_output = self.tmp_file_path.read_text()
        self.assertEqual(expected_output, actual_output)

    def test_if_file_does_not_share_root_the_full_path_is_reported(self) -> None:
        input_data = {
            "source_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("/a/b/source_source_file"),
                        Path("/e/f/source_destination_file"),
                    ),
                ]
            },
            "binary_copied_entries": {
                "system/software": [
                    FileEntry(
                        Path("/a/b/binary_source_file"),
                        Path("/e/f/binary_destination_file"),
                    ),
                ]
            },
        }

        expected_output = "\n".join(
            [
                "Copied Source Files",
                "\tsystem/software:",
                "\t\tsource_source_file -> /e/f/source_destination_file",
                "Copied Binary Files",
                "\tsystem/software:",
                "\t\tbinary_source_file -> /e/f/binary_destination_file",
                "",
            ]
        )

        self.report.generate_report(
            copied_source_files=input_data["source_copied_entries"].items(),
            copied_binary_files=input_data["binary_copied_entries"].items(),
        )
        actual_output = self.tmp_file_path.read_text()
        self.assertEqual(expected_output, actual_output)


if __name__ == "__main__":
    unittest.main()
