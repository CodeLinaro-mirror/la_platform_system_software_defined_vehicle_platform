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

from collections import defaultdict
from pathlib import Path

from binary_pdk_file_report import BinaryPDKFileReport, FileEntry


class BinaryPDKFileReporter:
    report_adapter: BinaryPDKFileReport

    source_files_copied: dict[str, list[FileEntry]]
    binary_files_copied: dict[str, list[FileEntry]]

    def __init__(
        self,
        report: BinaryPDKFileReport,
    ) -> None:
        self.report_adapter = report
        self.source_files_copied = defaultdict(list)
        self.binary_files_copied = defaultdict(list)

    def add_copied_file(self, glob: str, source_file: Path, destination_file: Path):
        file_entry = FileEntry(
            source_file_path=source_file, destination_file_path=destination_file
        )
        self.source_files_copied[glob].append(file_entry)

    def add_copied_binary_file(
        self, glob: str, source_file: Path, destination_file: Path
    ):
        file_entry = FileEntry(
            source_file_path=source_file, destination_file_path=destination_file
        )
        self.binary_files_copied[glob].append(file_entry)

    def generate_report(self):
        self.report_adapter.generate_report(
            copied_source_files=self.source_files_copied.items(),
            copied_binary_files=self.binary_files_copied.items(),
        )
