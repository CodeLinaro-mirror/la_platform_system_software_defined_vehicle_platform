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

"""Parse logcat files passed as arguments and print statistics of boot stage timings."""

import argparse
import enum
import collections
import re
import sys
from typing import List, Dict, Optional, NamedTuple
import numpy as np

# list of stages to print
STAGES_TO_PRINT = [
    'kernel-boot',
    'init-first-stage-complete',
    'init-selinux-load-complete',
    'bootstrap-apex-loaded',
    'all-apex-loaded',
    'update-verifier-finished',
    'initial_boot_checkpoint',
    'boot-complete',
    'sdv-ethernet-setup',
    'sdv-ethernet-namespace-setup',
    'sdv-ethernet-sd-mesh-setup',
    'sdv-ethernet-dt-setup',
    'network-configured',
    'service-bundle-registry-started',
    'orch-started-parsing-bundle-configs',
    'orch-started-parsing-vm-config',
    'orch-finished-parsing-vm-config',
    'orch-finished-parsing-bundle-configs',
    'rpc-agent-started',
    'sd-agent-started',
    'dt-agent-started',
    'health-monitoring-started',
    'vpm-agent-started',
    'vsidl-provider-agent-started',
    'lifecycle-agent-started',
    'starting-all-bundles',
    'orchestrator-power-mode-subscription-started',
    'orchestrator-vehicle-mode-subscription-started',
    'someip-stack-agent-started',
    'orchestrator-custom-mode-subscription-started',
    'orchestrator-started',
    'someip-broker-agent-started',
    'diagnostics-accepting-connection',
    'diagnostics-started',
    'telemetry-service-started',
    'update-manager-started',
    'all-bundles-started',
]

class AgentStages(NamedTuple):
  name: str

  @property
  def process_starting(self):
    return f'{self.name}-process-starting'

  @property
  def process_started(self):
    return f'{self.name}-process-started'

  @property
  def started_main(self):
    return f'{self.name}-started-main'

  @property
  def started(self):
    return f'{self.name}-started'

class Agents(enum.Enum):
  DIAGNOSTIC = AgentStages('diagnostics')
  LIFECYCLE = AgentStages('lifecycle-agent')
  DT = AgentStages('dt-agent')
  RPC = AgentStages('rpc-agent')
  SD = AgentStages('sd-agent')
  SOMEIP_STACK = AgentStages('someip-stack-agent')
  SOMEIP_BROKER = AgentStages('someip-broker-agent')
  TELEMETRY_SERVICE = AgentStages('telemetry-service')
  HEALTH_MONITOR = AgentStages('health-monitoring')
  VSIDL_PROVIDER = AgentStages('vsidl-provider-agent')
  UPDATE_MANAGER = AgentStages('update-manager')
  ORCHESTRATOR = AgentStages('orchestrator')
  UPDATE_VERIFIER = AgentStages('update-verifier')
  VPM_AGENT = AgentStages('vpm-agent')

# every agent has 4 stages:
# - init start a process for that agent - (launched time in Interval class)
# - init successfully allocate the process and agent has PID - (started time in Interval class)
# - agent enter the main function (first message from agent main is logged) - (active time in Interval class)
# - agent is ready - (complete time in Interval class)
# The following dict maps agent names to stages
INTERVALS_TO_PRINT = {
    s.name: [s.value.process_starting, s.value.process_started, s.value.started_main, s.value.started] for s in Agents
}

class Stage:
  """A tuple representing a specific stage in the boot process."""

  def __init__(self, name: str, regex: str, tag: Optional[str] = None, use_latest_match: bool = False):
    # Arbitrary name of the stage.
    self.name = name
    # Logcat tag to search for in logcat.
    self.tag = tag
    # Regex to match against logcat message.
    self.regex = regex
    # Latest time at which a logcat log was found matching the tag and regex.
    self.complete_time = None
    # update complete time if multiple line matches
    self.use_latest_match = use_latest_match


class Interval:
    """Intervals are defined by 4 marks and give the span between them."""

    def __init__(self, launched: float, started: float, active: float, complete: float):
        """
         every agent has 4 stages:
         - launched: is time when init script triggers the spawn of a new process
         - started: is when the process triggered by init script has been successfully
           created an a PID has been assigned
         - active: the agent enters the main function (this means the first message from agent is logged)
         - complete: the log confirming the agent started correctly
        """
        self.launched = launched
        self.started = started
        self.active = active
        self.complete = complete

    def completion_time(self):
        if self.complete is None or self.started is None:
            return None
        return self.complete - self.started

    def active_time(self):
        if self.complete is None or self.active is None:
            return None
        return self.complete - self.active

    def started_time(self):
        if self.started is None or self.launched is None:
            return None
        return self.started - self.launched


def get_timings_from_logcat(
    logcat_file: str,
) -> Dict[str, Optional[float]]:
  """Parse the logcat output and extract a stage-name => time-in-seconds-since-boot dict with the results.

  If some stage was unexpectedly not reached, its time will be None.
  """
  logcat_stages = {
      Stage(name='kernel-boot', tag='init', regex=r'init first stage started!'),
      Stage(
          name='init-first-stage-complete',
          tag='init',
          regex=r'Opening SELinux policy',
      ),
      Stage(
          name='init-selinux-load-complete',
          tag='init',
          regex=r'init second stage started!',
      ),
      Stage(
          name='bootstrap-apex-loaded',
          tag='apexd-bootstrap',
          regex=r'OnBootstrap done, duration=',
      ),
      Stage(
          name='bootstrap-apex-loaded-start',
          tag='apexd-bootstrap',
          regex=r"starting service 'apexd-bootstrap'",
      ),
      Stage(
          name='bootstrap-apex-loaded-started',
          tag='apexd-bootstrap',
          regex=r"started service 'apexd-bootstrap'",
      ),
      Stage(
          name='all-apex-loaded', tag='apexd', regex=r'OnStart done, duration='
      ),
      Stage(name='boot-complete', regex=r'VIRTUAL_DEVICE_BOOT_COMPLETED'),
      Stage(
          name='sdv-ethernet-setup',
          regex=r'sdv-ethernet-setup has started successfully',
      ),
      Stage(
          name='sdv-ethernet-namespace-setup',
          regex=r'sdv-ethernet-namespace-setup has started successfully',
      ),
      Stage(
          name='sdv-ethernet-sd-mesh-setup',
          regex=r'sdv-ethernet-sd-mesh-setup has started successfully',
      ),
      Stage(
          name='sdv-ethernet-dt-setup',
          regex=r'sdv-ethernet-dt-setup has started successfully',
      ),
      Stage(
          name='initial_boot_checkpoint',
          regex=r'initial_boot_checkpoint has started successfully',
      ),
      Stage(
          name='diagnostics-accepting-connection',
          tag='sdv_diagnostics_agent',
          regex=r'sdv_diagnostics_agent accepts external connections',
      ),
      Stage(
          name='update-verifier-finished',
          tag='update_verifier',
          regex=r'Leaving update_verifier',
      ),
      Stage(
          name='updates-recover-partition-started',
          tag='',
          regex=r'recover_partition has started successfully"',
      ),
      # update-verifier stages
      Stage(
          name=Agents.UPDATE_VERIFIER.value.started,
          tag='update_verifier',
          regex=r'Leaving update_verifier',
      ),
      Stage(
          name=Agents.UPDATE_VERIFIER.value.started_main,
          tag='update_verifier',
          regex=r'',
      ),
      Stage(
          name=Agents.UPDATE_VERIFIER.value.process_started,
          regex=r"started service 'update_verifier'",
      ),
      Stage(
          name=Agents.UPDATE_VERIFIER.value.process_starting,
          regex=r"starting service 'update_verifier'...",
      ),
      # vpm-agent stages
      Stage(
          name=Agents.VPM_AGENT.value.started,
          tag='sdv_vpm_agent',
          regex=r'sdv_vpm_agent has started successfully',
      ),
      Stage(
          name=Agents.VPM_AGENT.value.started_main,
          tag='sdv_vpm_agent',
          regex=r'',
      ),
      Stage(
          name=Agents.VPM_AGENT.value.process_started,
          regex=r"started service 'sdv_vpm_agent'",
      ),
      Stage(
          name=Agents.VPM_AGENT.value.process_starting,
          regex=r"starting service 'sdv_vpm_agent'...",
      ),
      # diagnostic agent stages
      Stage(
          name=Agents.DIAGNOSTIC.value.started,
          tag='sdv_diagnostics_agent',
          regex=r'sdv_diagnostics_agent has started successfully',
      ),
      Stage(
          name=Agents.DIAGNOSTIC.value.started_main,
          tag='sdv_diagnostics_agent',
          regex=r'',
      ),
      Stage(
          name=Agents.DIAGNOSTIC.value.process_started,
          regex=r"... started service 'sdv_diagnostics_agent' has pid",
      ),
      Stage(
          name=Agents.DIAGNOSTIC.value.process_starting,
          regex=r"starting service 'sdv_diagnostics_agent'...",
      ),
      Stage(
          name='service-bundle-registry-started',
          regex=r'sdv_service_bundles_registry_agent has started successfully',
      ),
      # lifecycle agent stages
      Stage(
          name=Agents.LIFECYCLE.value.started,
          tag='lifecycle_manager',
          regex=r'sdv_lifecycle_agent has started successfully',
      ),
      Stage(
          name=Agents.LIFECYCLE.value.started_main,
          tag='lifecycle_manager',
          regex=r'',  # Assuming this represents the main function entry, adjust if needed
      ),
      Stage(
          name=Agents.LIFECYCLE.value.process_started,
          regex=r"... started service 'sdv_lifecycle_agent'",
      ),
      Stage(
          name=Agents.LIFECYCLE.value.process_starting,
          regex=r"starting service 'sdv_lifecycle_agent'...",
      ),
      # orchestrator stages
      # Agents.ORCHESTRATOR.value.started is calculated in add_derived_timings
      Stage(
          name=Agents.ORCHESTRATOR.value.started_main,
          tag='sdv_orchestration_agent',
          regex=r'',
      ),
      Stage(
          name=Agents.ORCHESTRATOR.value.process_started,
          regex=r"... started service 'sdv_orchestration_agent'",
      ),
      Stage(
          name=Agents.ORCHESTRATOR.value.process_starting,
          regex=r"starting service 'sdv_orchestration_agent'...",
      ),
      Stage(
          name='orchestrator-custom-mode-subscription-started',
          tag='sdv_orchestration_agent',
          regex=r'sdv_orchestration_agent custom subscription vm.*has started successfully',
      ),
      Stage(
          name='orchestrator-vehicle-mode-subscription-started',
          tag='sdv_orchestration_agent',
          regex=r'sdv_orchestration_agent vehicle subscription has started successfully',
      ),
      Stage(
          name='orchestrator-power-mode-subscription-started',
          tag='sdv_orchestration_agent',
          regex=r'sdv_orchestration_agent power subscription has started successfully',
      ),
      # telemetry-service stages
      Stage(
          name=Agents.TELEMETRY_SERVICE.value.started,
          tag='SdvTelemetryService',
          regex=r'sdv_telemetry_service_agent has started successfully',
      ),
      Stage(
          name=Agents.TELEMETRY_SERVICE.value.started_main,
          tag='SdvTelemetryService',
          regex=r'',
      ),
      Stage(
          name=Agents.TELEMETRY_SERVICE.value.process_started,
          regex=r"started service 'sdv_telemetry_service_agent'",
      ),
      Stage(
          name=Agents.TELEMETRY_SERVICE.value.process_starting,
          regex=r"starting service 'sdv_telemetry_service_agent'...",
      ),
      # health-monitor stages
      Stage(
          name=Agents.HEALTH_MONITOR.value.started,
          tag='sdv_hm',
          regex=r'sdv_health_monitor has started successfully',
      ),
      Stage(
          name=Agents.HEALTH_MONITOR.value.started_main,
          tag='sdv_hm',
          regex=r'',
      ),
      Stage(
          name=Agents.HEALTH_MONITOR.value.process_started,
          regex=r"started service 'sdv_health_monitor'",
      ),
      Stage(
          name=Agents.HEALTH_MONITOR.value.process_starting,
          regex=r"starting service 'sdv_health_monitor'...",
      ),
      # vsidl-provider-agent stages
      Stage(
          name=Agents.VSIDL_PROVIDER.value.started,
          tag='sdv_vsidl_provider_a',
          regex=r'sdv_vsidl_provider_agent has started successfully',
      ),
      Stage(
          name=Agents.VSIDL_PROVIDER.value.started_main,
          tag='sdv_vsidl_provider_a',
          regex=r'',
      ),
      Stage(
          name=Agents.VSIDL_PROVIDER.value.process_started,
          regex=r"started service 'sdv_vsidl_provider_agent'",
      ),
      Stage(
          name=Agents.VSIDL_PROVIDER.value.process_starting,
          regex=r"starting service 'sdv_vsidl_provider_agent'...",
      ),
      # update-manager stages
      Stage(
          name=Agents.UPDATE_MANAGER.value.started,
          tag='sdv_update_manager_a',
          regex=r'sdv_update_manager_agent has started successfully',
      ),
      Stage(
          name=Agents.UPDATE_MANAGER.value.started_main,
          tag='sdv_update_manager_a',
          regex=r'',  # Adjust if you have a specific log for main entry
      ),
      Stage(
          name=Agents.UPDATE_MANAGER.value.process_started,
          regex=r"started service 'sdv_update_manager_agent'",
      ),
      Stage(
          name=Agents.UPDATE_MANAGER.value.process_starting,
          regex=r"starting service 'sdv_update_manager_agent'...",
      ),
      # someip-stack-agent stages
      Stage(
          name=Agents.SOMEIP_STACK.value.started,
          tag='sdv_someip_stack_agent',
          regex=r'SOME/IP routing ready',
      ),
      Stage(
          name=Agents.SOMEIP_STACK.value.started_main,
          tag='sdv_someip_stack_agent',
          regex=r'',
      ),
      Stage(
          name=Agents.SOMEIP_STACK.value.process_started,
          regex=r"started service 'sdv_someip_stack_agent'",
      ),
      Stage(
          name=Agents.SOMEIP_STACK.value.process_starting,
          regex=r"starting service 'sdv_someip_stack_agent'...",
      ),
      # someip-broker-agent stages
      Stage(
          name=Agents.SOMEIP_BROKER.value.started,
          tag='someip_broker_agent',
          regex=r'SOME/IP Broker has started successfully',
      ),
      Stage(
          name=Agents.SOMEIP_BROKER.value.started_main,
          tag='someip_broker_agent',
          regex=r'',  # You might need to adjust this regex
      ),
      Stage(
          name=Agents.SOMEIP_BROKER.value.process_started,
          regex=r"started service 'sdv_someip_broker_agent'",
      ),
      Stage(
          name=Agents.SOMEIP_BROKER.value.process_starting,
          regex=r"starting service 'sdv_someip_broker_agent'...",
      ),
       # dt-agent stages
      Stage(
          name=Agents.DT.value.started,
          tag='sdv_dt_agent',
          regex=r'dt_agent has started successfully',
      ),
      Stage(
          name=Agents.DT.value.started_main,
          tag='sdv_dt_agent',
          regex=r'',
      ),
      Stage(
          name=Agents.DT.value.process_started,
          regex=r"... started service 'dt_agent'",
      ),
      Stage(
          name=Agents.DT.value.process_starting,
          regex=r"starting service 'dt_agent'...",
      ),
      # rpc-agent stages
      Stage(
          name=Agents.RPC.value.started,
          tag='RpcAgent',
          regex=r'rpcagent has started successfully',
      ),
      Stage(
          name=Agents.RPC.value.started_main,
          tag='RpcAgent',
          regex=r'',
      ),
      Stage(
          name=Agents.RPC.value.process_started,
          regex=r"started service 'rpcagent'",
      ),
      Stage(
          name=Agents.RPC.value.process_starting,
          regex=r"starting service 'rpcagent'...",
      ),
      # sd-agent stages
      Stage(
          name=Agents.SD.value.started,
          tag='SdvServiceManagerServer',
          regex=r'SD Agent has started successfully',
      ),
      Stage(
          name=Agents.SD.value.started_main,
          tag='SdvServiceManagerServer',
          regex=r'',
      ),
      Stage(
          name=Agents.SD.value.process_started,
          regex=r"started service 'sdv_sd_agent'",
      ),
      Stage(
          name=Agents.SD.value.process_starting,
          regex=r"starting service 'sdv_sd_agent'...",
       ),
      Stage(
          name='starting-all-bundles',
          tag='sdv_orchestration_agent',
          regex=r'VPM callback received vpm update \'Default\' with state',
      ),
      Stage(
          name='all-bundles-started',
          tag='sdv_orchestration_agent',
          regex=r'Finished processing mode update Power: "POWER_OFF_EXIT',
      ),
      Stage(
          name='orch-started-parsing-vm-config',
          tag='sdv_orchestration_agent',
          regex=r'sdv_orch_dist_config::configuration_parser: Started loading vm_config',
      ),
      Stage(
          name='orch-finished-parsing-vm-config',
          tag='sdv_orchestration_agent',
          regex=r'sdv_orch_dist_config::configuration_parser: Finished loading vm_config',
      ),
      Stage(
          name='orch-started-parsing-bundle-configs',
          tag='sdv_orchestration_agent',
          regex=r'sdv_orch_dist_config::configuration_parser: Started loading all service bundles orch configs.',
      ),
      Stage(
          name='orch-finished-parsing-bundle-configs',
          tag='sdv_orchestration_agent',
          regex=r'sdv_orch_dist_config::configuration_parser: Finished loading all service bundles orch configs.',
      ),
  }

  with open(logcat_file, 'rb') as f:
    for line in f.readlines():
      try:
        line = line.decode()
      except:
        print(f'ignoring non-UTF8 line: {repr(line)}', file=sys.stderr)
        continue

      # Example log line:
      #       .- time since boot
      #       |      .- process ID
      #       |      |     .- thread ID
      #       |      |     |  .- log level
      #       |      |     |  |  .- log tag (optional)
      #       |      |     |  |  |        .- message
      #       v      v     v  v  v        v
      #     6.999   313   313 W tag     : sdv-ethernet-setup has started successfully

      if ':' not in line:
        # e.g. ---- beginning of system
        continue

      header, message = line.strip().split(':', maxsplit=1)
      time_s, *args, tag = header.strip().split()

      for stage in logcat_stages:
        if stage.complete_time is not None and not stage.use_latest_match:
          # keep the first occurrence in case there are multiple matches
          continue
        if stage.tag and not tag.startswith(stage.tag):
          continue
        if not re.search(stage.regex, message):
          continue
        stage.complete_time = float(time_s)
  return {stage.name: stage.complete_time for stage in logcat_stages}


def add_derived_timings(
    timings: Dict[str, Optional[float]],
) -> Dict[str, Optional[float]]:
  """Add timings derived from multiple logs that may not happen in sequence."""

  def max_or_none(timings):
    """Get max of all non-None values in timings, or None if it only contains None."""
    non_none_timings = [t for t in timings if t]
    if non_none_timings:
      return max(non_none_timings)
    return None

  def max_if_all_not_none(timings):
    """Return None if at least one None value in timings, otherwise return max"""
    if None in timings:
      return None
    return max(timings)

  return timings | {
      'network-configured': max_or_none([
          timings['sdv-ethernet-setup'],
          timings['sdv-ethernet-namespace-setup'],
          timings['sdv-ethernet-sd-mesh-setup'],
          timings['sdv-ethernet-dt-setup'],
      ]),
      # orchestrator starts 3 threads
      #  * one connects to vehicle modes through DT
      #  * one connects to power modes through binder
      #  * one connects to custom modes through DT (1 x VM)
      # and we consider that orchestrator started when all those 3
      # connections have been established. The following regex matches
      # all 3 stages, so we consider the latest messages
      # as the "orchestrator" has complete.
      Agents.ORCHESTRATOR.value.started: max_if_all_not_none([
        timings['orchestrator-custom-mode-subscription-started'],
        timings['orchestrator-vehicle-mode-subscription-started'],
        timings['orchestrator-power-mode-subscription-started'],
      ]),
  }


def print_summary(results: List[Dict[str, float]]):
  """Summarize a list of parsed boot stage timing lists and print it to stdout."""

  # all results must have the same set of stages
  assert all(x.keys() == results[0].keys() for x in results)

  # convert List[Dict[str, float]] to Dict[str, List[float]]
  timings_by_stage_name = {
      stage: np.array([stages[stage] for stages in results])
      for stage in results[0] if stage in STAGES_TO_PRINT
  }

  stage_order = list(
      sorted(
          timings_by_stage_name,
          key=lambda name: min(val or 1e100 for val in timings_by_stage_name[name]),
      )
  )

  stage_name_len = max(len(x) for x in timings_by_stage_name)
  print(f'Statistics of {len(results)} runs:')
  print(
      f'{"stage":{stage_name_len}} {"count":>8} {"min[s]":>8} {"p50[s]":>8} {"p90[s]":>8} {"max[s]":>8} {"mean[s]":>8} {"stdev[s]":>8}'
  )
  for stage_name in stage_order:
    stage_timings = timings_by_stage_name[stage_name]
    timings = [t for t in stage_timings if t is not None]
    assert all(t >= 0 for t in timings), f'time since boot < 0, something went *very* wrong'

    if len(timings) == 0:
      print(f'warning: stage {stage_name} never reached, ignoring', file=sys.stderr)
      continue
    elif len(timings) != len(stage_timings):
      print(
          (f'warning: stage {stage_name} reached in {len(timings)}/{len(stage_timings)}'
           + 'runs, calculating stats from successful ones only'),
          file=sys.stderr,
      )

    p0, p50, p90, p100 = np.percentile(timings, [0, 50, 90, 100])
    mean = np.mean(timings)
    stdev = np.std(timings)
    print(
        f'{stage_name:{stage_name_len}} {len(timings):>8} {p0:>8.3f} {p50:>8.3f} {p90:>8.3f} {p100:>8.3f} {mean:>8.3f} {stdev:>8.3f}'
    )


def get_intervals(results: List[Dict[str, Dict[str, Optional[float]]]]):
  """returns a dictionary with key,the interval name and value the array of intervals for each result"""

  # all intervals needs to have 4 stages
  for interval_name, stage_names in INTERVALS_TO_PRINT.items():
    assert len(stage_names) == 4

  # for every result I create a Dict of interval
  # following the intervals_name
  all_intervals = {interval_name: [] for interval_name in INTERVALS_TO_PRINT.keys()}
  for result in results:
    for interval_name, stage_names in INTERVALS_TO_PRINT.items():
      stages = [result.get(stage_name) for stage_name in stage_names]
      all_intervals[interval_name].append(Interval(stages[0], stages[1], stages[2], stages[3]))
  return all_intervals


def print_intervals(intervals: List[Dict[str, List[float]]]):
  """Prints a summary of agent timings across multiple iterations."""

  # Print summary
  print(
      "{:<35} {:<15} {:<15} {:<15} {:<15} {:<15}".format(
          "agent",
          "count",
          "all(mean[s])",
          "all(min[s])",
          "all(max[s])",
          "main(mean[s])",
      )
  )

  for stage_name, _intervals in sorted(intervals.items()):  # Print in alphabetical order
    completion_times = [interval.completion_time() for interval in _intervals if interval.completion_time() is not None]
    active_times = [interval.active_time() for interval in _intervals if interval.active_time() is not None]
    for interval in _intervals:
        if interval.started_time() > 0.04:
            print(f'warning: stage {stage_name} took {interval.started_time():.3f}, more than 0.2s to start')
    time_to_complete_mean = np.mean(completion_times)
    time_to_complete_min = np.min(completion_times)
    time_to_complete_max = np.max(completion_times)
    time_to_complete_main_mean = np.mean(active_times)

    print(
          "{:<35} {:<15} {:<15} {:<15} {:<15} {:<15}".format(
            stage_name,
            len(completion_times),
            f"{time_to_complete_mean:.3f}",
            f"{time_to_complete_min:.3f}",
            f"{time_to_complete_max:.3f}",
            f"{time_to_complete_main_mean:.3f}",
        )
    )


parser = argparse.ArgumentParser('Print boot log summary collected out of multiple logcat files')
parser.add_argument('logcat_file', nargs='+', type=str, help='path to logcat file')
args = parser.parse_args()

results = []

for file in args.logcat_file:
  timings = get_timings_from_logcat(file)
  timings = add_derived_timings(timings)
  results.append(timings)

print_summary(results)
intervals = get_intervals(results)
print_intervals(intervals)
