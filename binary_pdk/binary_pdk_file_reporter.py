# Copyright 2024 Google LLC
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
