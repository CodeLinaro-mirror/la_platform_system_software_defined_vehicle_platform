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

import dataclasses
import json
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path
from typing import ItemsView, TextIO


@dataclass
class FileEntry:
    source_file_path: Path
    destination_file_path: Path


class BinaryPDKFileReport:
    report_path: Path
    source_dir: Path
    destination_dir: Path

    def __init__(
        self, report_path: Path, source_dir: Path, destination_dir: Path
    ) -> None:
        self.report_path = report_path
        self.source_dir = source_dir
        self.destination_dir = destination_dir

    def generate_report(
        self,
        copied_source_files: ItemsView[str, list[FileEntry]],
        copied_binary_files: ItemsView[str, list[FileEntry]],
    ):
        raise NotImplementedError(
            "Report Generation needs to be implemented in a child class!"
        )

    def _format_path(self, input_path: Path, relative_to: Path) -> str:
        if input_path.is_relative_to(relative_to):
            return str(input_path.relative_to(relative_to))
        else:
            return str(input_path)


class DataClassJsonSerializer(json.JSONEncoder):
    def default(self, o: any):
        if dataclasses.is_dataclass(o):
            return dataclasses.asdict(o)
        return super().default(o)


class BinaryPDKJsonFileReport(BinaryPDKFileReport):
    def generate_report(
        self,
        copied_source_files: ItemsView[str, list[FileEntry]],
        copied_binary_files: ItemsView[str, list[FileEntry]],
    ):
        source_entries: dict[str, list[dict[str, str]]] = defaultdict(list)
        binary_entries: dict[str, list[dict[str, str]]] = defaultdict(list)

        for glob, copied_files in copied_source_files:
            source_entries[glob] = self._generate_file_entry_list(
                glob=glob, copied_files=copied_files
            )

        for glob, copied_files in copied_binary_files:
            binary_entries[glob] = self._generate_file_entry_list(
                glob=glob, copied_files=copied_files
            )

        with self.report_path.open("w") as report_file:
            json_data = {
                "source_copied_entries": source_entries,
                "binary_copied_entries": binary_entries,
            }
            json.dump(json_data, report_file)

    def _generate_file_entry_list(
        self, glob: str, copied_files: list[FileEntry]
    ) -> list[dict[str, str]]:
        file_entries = []
        for entry in copied_files:
            file_entries.append(
                {
                    "source_file_path": self._format_path(
                        entry.source_file_path, self.source_dir
                    ),
                    "destination_file_path": self._format_path(
                        entry.destination_file_path, self.destination_dir
                    ),
                }
            )
        return file_entries


class BinaryPDKTextFileReport(BinaryPDKFileReport):
    def generate_report(
        self,
        copied_source_files: ItemsView[str, list[FileEntry]],
        copied_binary_files: ItemsView[str, list[FileEntry]],
    ):
        with self.report_path.open("w") as report_file:
            report_file.write("Copied Source Files\n")
            for glob, copied_files in copied_source_files:
                self._generate_glob_report_section(report_file, glob, copied_files)

            report_file.write("Copied Binary Files\n")
            for glob, copied_files in copied_binary_files:
                self._generate_glob_report_section(report_file, glob, copied_files)

    def _generate_glob_report_section(
        self, report_file: TextIO, glob: str, copied_files: list[FileEntry]
    ):
        report_file.write(f"\t{glob}:\n")
        for entry in copied_files:
            source_path_formatted = self._format_path(
                entry.source_file_path, self.source_dir
            )
            destination_path_formatted = self._format_path(
                entry.destination_file_path, self.destination_dir
            )
            report_file.write(
                f"\t\t{source_path_formatted} -> {destination_path_formatted}\n"
            )
