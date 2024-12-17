# Copyright 2024 Google LLC
import unittest

from module_info import Module, partition_from_module_name
from module_info_types import Class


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


class TestModuleInfo(unittest.TestCase):
    def test_class_property_returns_ignored_class_in_case_we_only_have_one_class(
        self,
    ) -> None:
        example_module = {
            "module_name": "test_module",
            "class": ["RLIB_LIBRARIES"],
            "path": ["random_path"],
        }
        module = Module(data=example_module, parent=None)

        self.assertEqual(module.class_, Class.RLIB_LIBRARIES)

    def test_class_property_returns_not_ignored_class_when_we_have_two_classes(
        self,
    ) -> None:
        example_module = {
            "module_name": "test_module",
            "class": ["RLIB_LIBRARIES", "SHARED_LIBRARIES"],
            "path": ["random_path"],
        }
        module = Module(data=example_module, parent=None)

        self.assertEqual(module.class_, Class.SHARED_LIBRARIES)

    def test_class_property_returns_first_ignored_class_when_we_have_two_ignored_classes(
        self,
    ) -> None:
        example_module = {
            "module_name": "test_module",
            "class": ["RLIB_LIBRARIES", "STATIC_LIBRARIES"],
            "path": ["random_path"],
        }
        module = Module(data=example_module, parent=None)

        self.assertEqual(module.class_, Class.RLIB_LIBRARIES)

    def test_class_property_returns_first_not_ignored_class_when_we_have_two_not_ignored_classes(
        self,
    ) -> None:
        example_module = {
            "module_name": "test_module",
            "class": ["EXECUTABLES", "SHARED_LIBRARIES"],
            "path": ["random_path"],
        }
        module = Module(data=example_module, parent=None)

        with self.assertRaisesRegexp(RuntimeError, "test_module has more than one relevant class!"):
            _ = module.class_


if __name__ == "__main__":
    unittest.main()
