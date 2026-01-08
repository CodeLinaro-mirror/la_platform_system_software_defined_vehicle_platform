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
from typing import ItemsView
import unittest
from binary_pdk_file_report import BinaryPDKFileReport, FileEntry
from binary_pdk_file_reporter import BinaryPDKFileReporter


class BinaryPDKTestFileReport(BinaryPDKFileReport):
    copied_binary_files: ItemsView[str, list[FileEntry]] | None = None
    copied_source_files: ItemsView[str, list[FileEntry]] | None = None

    def generate_report(
        self,
        copied_source_files: ItemsView[str, list[FileEntry]],
        copied_binary_files: ItemsView[str, list[FileEntry]],
    ):
        self.copied_binary_files = copied_binary_files
        self.copied_source_files = copied_source_files


class TestBinaryPDKFileReporter(unittest.TestCase):
    def setUp(self) -> None:
        self.report = BinaryPDKTestFileReport(
            Path("imaginary_test_report_path"), Path("/a/b"), Path("/c/d")
        )
        self.reporter = BinaryPDKFileReporter(report=self.report)

    def tearDown(self) -> None:
        self.reporter = None
        self.report = None

    def test_a_copied_source_file_is_reported_as_copied_in_source(self) -> None:
        expected_copied_source_files = {
            "source/software/*": [
                FileEntry(
                    Path("/a/b/source/software/Android.bp"),
                    Path("/c/d/source/software/Android.bp"),
                )
            ]
        }.items()

        self.reporter.add_copied_file(
            "source/software/*",
            Path("/a/b/source/software/Android.bp"),
            Path("/c/d/source/software/Android.bp"),
        )
        self.reporter.generate_report()

        actual_copied_source_files = self.report.copied_source_files

        self.assertEqual(expected_copied_source_files, actual_copied_source_files)

    def test_a_copied_binary_file_is_reported_as_copied_in_binary(self) -> None:
        expected_copied_binary_files = {
            "binaries/software/*": [
                FileEntry(
                    Path("/a/b/binaries/software/Android.bp"),
                    Path("/c/d/binaries/software/Android.bp"),
                )
            ]
        }.items()

        self.reporter.add_copied_binary_file(
            "binaries/software/*",
            Path("/a/b/binaries/software/Android.bp"),
            Path("/c/d/binaries/software/Android.bp"),
        )
        self.reporter.generate_report()

        actual_copied_binary_files = self.report.copied_binary_files

        self.assertEqual(expected_copied_binary_files, actual_copied_binary_files)

    def test_a_file_copied_twice_is_reported_twice(self) -> None:
        expected_copied_binary_files = {
            "binaries/software/*": [
                FileEntry(
                    Path("/a/b/binaries/software/Android.bp"),
                    Path("/c/d/binaries/software/Android.bp"),
                ),
                FileEntry(
                    Path("/a/b/binaries/software/Android.bp"),
                    Path("/c/d/binaries/software/Android.bp"),
                ),
            ]
        }.items()

        self.reporter.add_copied_binary_file(
            "binaries/software/*",
            Path("/a/b/binaries/software/Android.bp"),
            Path("/c/d/binaries/software/Android.bp"),
        )
        self.reporter.add_copied_binary_file(
            "binaries/software/*",
            Path("/a/b/binaries/software/Android.bp"),
            Path("/c/d/binaries/software/Android.bp"),
        )
        self.reporter.generate_report()

        actual_copied_binary_files = self.report.copied_binary_files

        self.assertEqual(expected_copied_binary_files, actual_copied_binary_files)


if __name__ == "__main__":
    unittest.main()
