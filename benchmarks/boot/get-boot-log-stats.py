#!/usr/bin/env python3
# Copyright 2023 Google LLC

"""Parse logcat files passed as arguments and print statistics of boot stage timings."""

import argparse
import collections
import re
import sys
import typing
import numpy as np


class Stage:
  """A tuple representing a specific stage in the boot process."""

  def __init__(self, name: str, regex: str, tag: typing.Optional[str] = None):
    # Arbitrary name of the stage.
    self.name = name
    # Logcat tag to search for in logcat.
    self.tag = tag
    # Regex to match against logcat message.
    self.regex = regex
    # Latest time at which a logcat log was found matching the tag and regex.
    self.complete_time = None


def get_timings_from_logcat(
    logcat_file: str,
) -> typing.Dict[str, typing.Optional[float]]:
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
      Stage(
          name='vpm-agent-started',
          tag='sdv_vpm_agent',
          regex=r'sdv_vpm_agent has started successfully',
      ),
      Stage(
          name='diagnostics-started',
          tag='sdv_diagnostics_agent',
          regex=r'sdv_diagnostics_agent has started successfully',
      ),
      Stage(
          name='service-bundle-registry-started',
          regex=r'sdv_service_bundles_registry_agent has started successfully',
      ),
      Stage(
          name='lifecycle-agent-started',
          tag='lifecycle_manager',
          regex=r'sdv_lifecycle_agent has started successfully',
      ),
      Stage(
          name='orchestrator-started',
          tag='sdv_orchestration_agent',
          regex=r'sdv_orchestration_agent.*has started successfully',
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
      Stage(
          name='update-manager-started',
          tag='sdv_update_manager_a',
          regex=r'sdv_update_manager_agent has started successfully',
      ),
      Stage(
          name='vsidl-provider-agent-started',
          tag='sdv_vsidl_provider_a',
          regex=r'sdv_vsidl_provider_agent has started successfully',
      ),
      Stage(
          name='sd-agent-started',
          tag='SdvServiceManagerServer',
          regex=r'SD Agent has started successfully',
      ),
      Stage(
          name='telemetry-service-started',
          tag='SdvTelemetryService',
          regex=r'sdv_telemetry_service_agent has started successfully',
      ),
      Stage(
          name='health-monitoring-started',
          tag='sdv_hm',
          regex=r'sdv_health_monitor has started successfully',
      ),
      Stage(
          name='someip-broker-agent-started',
          tag='someip_broker_agent',
          regex=r'SOME/IP Broker has started successfully',
      ),
        Stage(
          name='dt-agent-started',
          tag='sdv_dt_agent',
          regex=r'dt_agent has started successfully',
      ),
         Stage(
          name='rpc-agent-started',
          tag='RpcAgent',
          regex=r'rpcagent has started successfully',
      ),
      Stage(
          name='starting-all-bundles',
          tag='sdv_orchestration_agent',
          regex=r'VPM callback received vpm update \'Default\' with state',
      ),
      Stage(
          name='all-bundles-started',
          tag='sdv_orchestration_agent',
          regex=r'Finished processing mode update Power with value "POWER_OFF_EXIT',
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
        if stage.tag and not tag.startswith(stage.tag):
          continue
        if not re.search(stage.regex, message):
          continue
        stage.complete_time = float(time_s)

  return {stage.name: stage.complete_time for stage in logcat_stages}


def add_derived_timings(
    timings: typing.Dict[str, typing.Optional[float]],
) -> typing.Dict[str, typing.Optional[float]]:
  """Add timings derived from multiple logs that may not happen in sequence."""

  def max_or_none(timings):
    """Get max of all non-None values in timings, or None if it only contains None."""
    non_none_timings = [t for t in timings if t]
    if non_none_timings:
      return max(non_none_timings)
    return None

  return timings | {
      'network-configured': max_or_none([
          timings['sdv-ethernet-setup'],
          timings['sdv-ethernet-namespace-setup'],
          timings['sdv-ethernet-sd-mesh-setup'],
          timings['sdv-ethernet-dt-setup'],
      ]),
  }


def print_summary(results: typing.List[typing.Dict[str, float]]):
  """Summarize a list of parsed boot stage timing lists and print it to stdout."""

  # all results must have the same set of stages
  assert all(x.keys() == results[0].keys() for x in results)

  # convert List[Dict[str, float]] to Dict[str, List[float]]
  timings_by_stage_name = {
      stage: np.array([stages[stage] for stages in results])
      for stage in results[0]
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

parser = argparse.ArgumentParser('Print boot log summary collected out of multiple logcat files')
parser.add_argument('logcat_file', nargs='+', type=str, help='path to logcat file')
args = parser.parse_args()

results = []

for file in args.logcat_file:
  timings = get_timings_from_logcat(file)
  timings = add_derived_timings(timings)
  results.append(timings)

print_summary(results)
