// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! # Logger utilities

pub fn is_valid_name(component_name: &str) -> bool {
    let len = component_name.len();
    if len < 1 {
        return false;
    }
    let mut last_char = None;
    for (i, item) in component_name.chars().enumerate() {
        if item == '.' {
            if i == 0 || i == len - 1 {
                // Do not allow first or last char to be a dot '.'
                return false;
            }
            // last_char is always Some because first char cannot be '.' and index is always >= 1
            if last_char.unwrap() == '.' {
                // Do not allow ".."
                return false;
            } else {
                last_char = Some(item);
                continue;
            }
        }
        if item == '_' || item == '-' || item == '@' || item == ':' || item.is_alphanumeric() {
            last_char = Some(item);
            continue;
        }
        return false;
    }
    true
}

#[test]
fn is_valid_property_name_component_name_allowed() {
    assert!(is_valid_name("android.sdv.corecomponent"))
}

#[test]
fn is_valid_property_name_special_characters_allowed() {
    assert!(is_valid_name("-.@:_"));
}

#[test]
fn is_valid_property_name_numbers_are_allowed() {
    assert!(is_valid_name("0123456789"));
}

#[test]
fn is_valid_property_name_spaces_not_allowed() {
    assert!(!is_valid_name("name with spaces"));
}

#[test]
fn is_valid_property_name_blank_lines_not_allowed() {
    assert!(!is_valid_name("component_\n"));
}

#[test]
fn is_valid_property_name_tabs_not_allowed() {
    assert!(!is_valid_name("component_\t"));
}

#[test]
fn is_valid_property_name_empty_string_not_allowed() {
    assert!(!is_valid_name(""));
}

#[test]
fn is_valid_property_name_cannot_start_with_dot() {
    assert!(!is_valid_name(".start_with_dot"));
}

#[test]
fn is_valid_property_name_cannot_end_with_dot() {
    assert!(!is_valid_name("end_with_dot."));
}

#[test]
fn is_valid_property_name_cannot_contain_consecutive_dots() {
    assert!(!is_valid_name("double_dot_.._in_middle"));
}
