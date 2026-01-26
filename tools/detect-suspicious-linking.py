#!/usr/bin/env python3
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

"""
A utility that detects targets that link to the same library both statically and
dynamically. Doing so may (but not necessarily will!) cause subtle issues at
runtime (for example, some Rust logs may not be logged at all - see
go/aaosbi-linking-libs-with-globals).

For usage instructions, run it with --help.
"""

import pygraphviz
import argparse
import subprocess
import sys
import os
import logging
from typing import Sequence, List, Set, NamedTuple

"""
Bazel target suffixes that indicate a static library.
"""
STATIC_SUFFIXES = ('_rlib', '_rlib_rlib-std', '_static')

"""
Bazel target suffixes that indicate a shared library.
"""
SHARED_SUFFIXES = ('_dylib', '_rlib_dylib-std', '_shared')


class Module:
  """
  Representation of a Bazel target.
  """

  def __init__(self, bazel_target: str):
    self.bazel_target = bazel_target
    self.dependencies: Set['Module'] = set()

  def is_static(self) -> bool:
    """Returns true if the target is a static library."""
    return any(self.bazel_target.endswith(suffix) for suffix in STATIC_SUFFIXES)

  def is_shared(self) -> bool:
    """Returns true if the target is a shared library."""
    return any(self.bazel_target.endswith(suffix) for suffix in SHARED_SUFFIXES)

  def base_name(self) -> str:
    """Returns the module name with the static/dynamic library indicator stripped. """
    for suffix in STATIC_SUFFIXES + SHARED_SUFFIXES:
      if self.bazel_target.endswith(suffix):
        return self.bazel_target.removesuffix(suffix)
    return self.bazel_target

  def soong_module_name(self):
    return self.bazel_target.split('/')[-1].split(':')[-1].split('--')[0]

  def android_bp_path(self) -> str:
    """Returns path to the Android.bp file that defines the module. """
    return os.path.join(os.getenv('ANDROID_BUILD_TOP'),
                        self.bazel_target.removeprefix('//').split(':')[0], 'Android.bp')

  def link_mode(self) -> str:
    """Returns the suffix that indicates if this is a static/shared library. """
    for suffix in STATIC_SUFFIXES + SHARED_SUFFIXES:
      if self.bazel_target.endswith(suffix):
        return suffix.lstrip('_')
    return ''

  def static_deps(self) -> Sequence['Module']:
    """
    Returns an iterable with all transitive static dependencies of this module.

    Note: only returns the static libraries that will be statically linked into
    this module. If this module depends on a shared library that itself depends
    on a static library, such library is not returned. For example, in this
    case:

        executable
           |- [static link] A
           '- [dynamic link] B
              '- [static link] C

    static_deps of "executable" will contain just A.
    """
    queue = list(self.dependencies)
    visited = set()
    while queue:
      mod = queue.pop()
      if mod not in visited:
        visited.add(mod)
        if mod.is_static():
          yield mod
          queue += mod.static_deps()

  def shared_deps(self) -> Sequence['Module']:
    """
    Returns an iterable with all transitive shared dependencies of this module.

    Note: also returns static libraries that are linked into dynamic
    dependencies of this module. For example, in this case:

        executable
           |- [static link] A
           '- [dynamic link] B
              '- [static link] C

    shared_deps of "executable" will contain B and C.
    """
    queue = list(self.dependencies)
    visited = set()
    while queue:
      mod = queue.pop()
      if mod not in visited:
        visited.add(mod)
        if mod.is_shared():
          yield mod
        # We consider a library a "shared dependency" if there exists a shared
        # library which contains symbols from the static library. For example:
        #
        #   executable
        #      |- [static link] A
        #      '- [dynamic link] B
        #         '- [static link] A
        #
        # In this case the executable's code will refer to symbols from the
        # static library embedded in the executable, but library B will refer to
        # its own copy of those symbols.
        #
        # To detect this case, consider static libraries linked into a shared
        # dependency also a shared dependency.
        #
        # TODO(b/279746452): also detect this case:
        #
        #   executable
        #     |- [dynamic link] A
        #     |  '- [static link] C
        #     '- [dynamic link] B
        #        '- [static link] C
        queue += mod.dependencies

  def suspicious_deps(self) -> Sequence[List['Module']]:
    """Find dependencies that are linked both dynamically and statically into this module"""
    static = { dep.base_name(): dep for dep in self.static_deps() }
    shared = { dep.base_name(): dep for dep in self.shared_deps() }
    double_deps = static.keys() & shared.keys()
    for dep in double_deps:
      yield [static[dep], shared[dep]]


def get_bazel_module_list(bazel_cmdline) -> Sequence[str]:
  """Execute bazel_cmdline and return each non-empty line."""
  logging.debug('Running: %s', bazel_cmdline)
  output = subprocess.check_output(bazel_cmdline,
                                   universal_newlines=True,
                                   stderr=subprocess.DEVNULL)
  for line in output.split('\n'):
    line = line.strip()
    if line:
      yield line


def expand_bazel_target(target: str) -> Sequence[str]:
  """Expand a bazel selector (e.g. //...) into a list of targets."""
  return get_bazel_module_list(['bazel', 'query', '--config', 'queryview', target])


class SuspiciousDependency(NamedTuple):
  """
  A dependency that links to the same library multiple times, both statically
  and dynamically.
  """

  # All the transitive dependency paths from a module to different versions
  # (static/shared) of the same library linked multiple times.
  paths: List[List[Module]]

  def soong_module_name(self):
    """The name of a Soong module that links to the library."""
    return self.paths[0][0].soong_module_name()

  def doubly_linked_dependency_name(self):
    """The Soong library module name that gets linked to multiple times."""
    return self.paths[0][-1].soong_module_name()


def list_violations(bazel_target: str) -> Sequence[SuspiciousDependency]:
  """
  Scan the dependency graph of bazel_target to find libraries that get linked to
  both statically and dynamically.
  """
  dot_source = subprocess.check_output([
      'bazel', 'query', '--config', 'queryview', f'deps({bazel_target})', '--output=graph',
      '--graph:node_limit=-1',  # no limit
  ], universal_newlines=True, stderr=subprocess.DEVNULL)
  graph = pygraphviz.AGraph(string=dot_source)

  modules = {name: Module(name) for name in graph.iternodes()}
  for src, dst in graph.iteredges():
    modules[src].dependencies.add(modules[dst])

  module = modules[bazel_target]

  is_broken = False
  for deps in module.suspicious_deps():
    yield SuspiciousDependency(paths=[
        [modules[target] for target in get_bazel_module_list([
            'bazel', 'query', '--config', 'queryview',
            f'somepath({module.bazel_target}, {d.bazel_target})'
        ])] for d in deps
    ])

def print_violations(violations: Sequence[SuspiciousDependency]):
  """
  Print the lists of violations in a human-readable form.
  """
  try:
    from termcolor import colored
  except ImportError:
    print('install termcolor for pretty output: sudo apt install python3-termcolor',
          file=sys.stderr)
    def colored(text, *args):
      return text

  for violation in violations:
    print(colored(violation.soong_module_name(), 'yellow')
          + colored(' links to ', 'red')
          + colored(violation.doubly_linked_dependency_name(), 'yellow')
          + colored(' both statically and dynamically:', 'red')
          + '\n  ' + '\n  '.join(path[-1].bazel_target for path in violation.paths))
    print('')
    for path in violation.paths:
      print(colored(violation.soong_module_name(), 'yellow') + ' defined in '
            + path[0].android_bp_path())
      for dep in path[1:]:
        print(colored(dep.link_mode(), 'green')
              + ' dependency on '
              + colored(dep.soong_module_name(), 'yellow')
              + ' defined in ' + dep.android_bp_path())
      print('')
    print('')

if __name__ == '__main__':
  logging.basicConfig(level=os.getenv('LOGLEVEL', 'INFO'))

  parser = argparse.ArgumentParser('Check for potential linking issues in a target')
  parser.add_argument('bazel_targets',
                      help='Bazel target to check',
                      type=str,
                      nargs='+')
  parser.add_argument('--allow',
                      help='Allow passed libraries to be linked to statically/dynamically',
                      type=str,
                      action='append',
                      default=[])
  parser.add_argument('--only-for-dependency',
                      help='Only check for mixed static/dynamic linking for given libraries',
                      type=str,
                      action='append',
                      default=[])
  args = parser.parse_args()

  logging.debug('Allowed simultaneous static+dynamic linking for: %s', args.allow)
  logging.debug('Checking simultaneous static+dynamic linking for: %s', args.only_for_dependency or 'all libraries')

  android_root = os.getenv('ANDROID_BUILD_TOP')
  if not android_root:
    print('ANDROID_BUILD_TOP environment variable is not defined. Did you run envsetup.sh + lunch?',
          file=sys.stderr)
    sys.exit(1)
  if not os.path.exists(os.path.join(android_root, 'out/soong/queryview/BUILD.bazel')):
    print('Bazel queryview BUILD files missing, running `m queryview` first', file=sys.stderr)
    # m is a bash function, so it's not available when called from this script.
    # We need to call the resolved command instead.
    subprocess.check_call([
        os.path.join(android_root, 'build/soong/soong_ui.bash'),
        '--build-mode',
        '--all-modules',
        '--dir=' + android_root,
        'queryview',
    ])

  logging.debug('Querying targets for inputs: %s', args.bazel_targets)
  targets = [target for arg in args.bazel_targets for target in expand_bazel_target(arg)]
  logging.debug('Targets to check: %s', targets)

  is_broken = False
  for target in targets:
    logging.debug('Processing %s', target)
    violations = list(list_violations(target))
    if violations:
      logging.debug('%s suspiciously links to: %s',
                    violations[0].soong_module_name(),
                    [v.doubly_linked_dependency_name() for v in violations])
      violations = [v for v in violations if v.doubly_linked_dependency_name() not in args.allow]
      if args.only_for_dependency:
        violations = [v for v in violations if v.doubly_linked_dependency_name() in args.only_for_dependency]
      if violations:
        print_violations(violations)
        is_broken = True

  if is_broken:
    print('WARNING: There are cases where mixed static+dynamic linking is desired. Results *will* '
          'include false positives. Use with care.', file=sys.stderr)
    sys.exit(1)
