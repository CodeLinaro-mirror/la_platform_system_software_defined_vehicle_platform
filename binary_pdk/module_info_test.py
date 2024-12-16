# Copyright 2024 Google LLC
import unittest

from module_info import partition_from_module_name


class TestModuleInfoUtilities(unittest.TestCase):

    def test_partition_from_module_name_returns_empty_if_no_partition_in_module_name(self) -> None:
        module_name = "funny_module"
        expected_partition = ""

        actual_module_name, actual_partition = partition_from_module_name(module_name)

        self.assertEqual(module_name, actual_module_name)
        self.assertEqual(expected_partition, actual_partition)

    def test_partition_from_module_name_with_dot_returns_empty_if_no_partition_in_module_name(self) -> None:
        module_name = "funny_module.not_a_partition"
        expected_partition = ""

        actual_module_name, actual_partition = partition_from_module_name(module_name)

        self.assertEqual(module_name, actual_module_name)
        self.assertEqual(expected_partition, actual_partition)

    def test_partition_from_module_name_with_module_on_vendor(self) -> None:
        module_name = "funny_module.vendor"
        expected_module_name = "funny_module"
        expected_partition = "_vendor"

        actual_module_name, actual_partition = partition_from_module_name(module_name)

        self.assertEqual(expected_module_name, actual_module_name)
        self.assertEqual(expected_partition, actual_partition)

    def test_partition_from_module_name_with_module_on_product(self) -> None:
        module_name = "funny_module.product"
        expected_module_name = "funny_module"
        expected_partition = "_product"


        actual_module_name, actual_partition = partition_from_module_name(module_name)

        self.assertEqual(expected_module_name, actual_module_name)
        self.assertEqual(expected_partition, actual_partition)
