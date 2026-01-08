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

# Because we want to test different data sizes and they should be known at compile time
# to avoid any potential unnecessary overhead, this tool generates the pub/sub benchmarks
# and the vsidl/protobuf files for the currently in config.py configured data sizes

from config import *

from pathlib import Path

def proto_name(n: int) -> str:
    if n >= mb(1):
        return str(n >> 20) + "MB"
    elif n >= kb(1):
        return str(n >> 10) + "KB"
    else:
        return str(n) + "B"

def rust_name(n: int) -> str:
    if n >= mb(1):
        return "Mb" + str(n >> 20)
    elif n >= kb(1):
        return "Kb" + str(n >> 10)
    else:
        return "B" + str(n)

def rust_fn_name(n: int) -> str:
    if n >= mb(1):
        return str(n >> 20) + "_mb"
    elif n >= kb(1):
        return str(n >> 10) + "_kb"
    else:
        return str(n) + "_b"

template_path = Path("templates")
def read_template(name):
    file = template_path / name

    with file.open("r") as f:
        content = f.read()

    return content

vsidl_template = read_template("templ.vsidl")
proto_base = read_template("templ.proto")
publisher_template = read_template("templ_publisher.rs")
subscriber_template = read_template("templ_subscriber.rs")
publisher_latency_template = read_template("templ_publisher_latency.rs")
subscriber_latency_template = read_template("templ_subscriber_latency.rs")

proto_template = """
message BenchmarkInfo%s {
  option (.sdv.vsidl.v1.publication) = {
    instances_enum: "BenchmarkTopic"
    message_count: 8
    model: SINGLE_PUB
  };
  bytes data = 1 [(sdv.vsidl.v1.variable_type_max_size) = %d];
}
"""

callback_template = """        sdv_benchmark_benchmark_info%s_cb: callback_for!(BenchmarkInfo%sTopics, BenchmarkInfo%s, received.clone()),"""

with open("catalog/benchmark.proto", "w") as f:
    f.write(proto_base)

    for ds in data_sizes:
        f.write(proto_template % (proto_name(ds), ds))

with open("catalog/benchmark.vsidl", "w") as f:
    type_owner = []
    publishers = []
    subscribers = []
    for ds in data_sizes:
        type_owner.append("\tunit_type { type: \"BenchmarkInfo%s\" }" % proto_name(ds))
        subscribers.append("\tsubscriber {\n\t\ttype: \"BenchmarkInfo%s\"\n\t\t" % proto_name(ds))
        publishers.append("\tpublisher {\n\t\ttype: \"BenchmarkInfo%s\"\n\t\t" % proto_name(ds))

    pubs_one = [x[:-1] + "\tinstance:\"TWO_WAYS_FW\"\n\t}" for x in publishers]
    subs_one = [x[:-1] + "\tinstance:\"TWO_WAYS_FW\"\n\t}" for x in subscribers]
    pubs_two = [x[:-1] + "\tinstance:\"TWO_WAYS_BW\"\n\t}" for x in publishers]
    subs_two = [x[:-1] + "\tinstance:\"TWO_WAYS_BW\"\n\t}" for x in subscribers]

    pubs_throughput = list(map(lambda x: x[:-1] + "\tinstance:\"ONE_WAY\"\n\t}", publishers))
    subs_throughput = list(map(lambda x: x[:-1] + "\tinstance:\"ONE_WAY\"\n\t}", subscribers))

    pub_latency = pubs_one + subs_two
    sub_latency = pubs_two + subs_one

    f.write(vsidl_template % (
        "\n".join(type_owner),
        "\n".join(pubs_throughput),
        "\n".join(subs_throughput),
        "\n".join(pub_latency),
        "\n".join(sub_latency)
    ))

with open("src/pubsub_throughput/publisher.rs", "w") as f:
    ds_str = "const DATA_EXP_RANGE: Range<u32> = %d..%d;" % data_size_bounds
    runs = []

    for ds in data_sizes:
        rs_name = rust_name(ds)
        prot_name = proto_name(ds)
        rs_fn_name = rust_fn_name(ds)

        runs.append(
            "    message_size_case!(BenchmarkInfo%s, %d);"
            % (prot_name, ds)
        )

    out = publisher_template.replace("//<RUN_BLOCK>", "\n".join(runs))
    f.write(out)

with open("src/pubsub_throughput/subscriber.rs", "w") as f:
    callbacks = []

    for ds in data_sizes:
        rs_name = rust_name(ds)
        prot_name = proto_name(ds)
        rs_fn_name = rust_fn_name(ds)

        callbacks.append(callback_template % (
            rs_fn_name, prot_name, prot_name
        ))

    out = subscriber_template.replace("//<CALLBACKS>", "\n".join(callbacks))
    f.write(out)

with open("src/pubsub_latency/publisher.rs", "w") as f:
    callbacks = []
    runs = []

    for ds in data_sizes:
        rs_name = rust_name(ds)
        prot_name = proto_name(ds)
        rs_fn_name = rust_fn_name(ds)

        callbacks.append("        sdv_benchmark_benchmark_info%s_cb: callback_for!(BenchmarkInfo%sTopics, BenchmarkInfo%s, ctx.clone(), tx.clone(), %d)," % (
            rs_fn_name, prot_name, prot_name, ds
        ))

        runs.append("    message_size_case!(BenchmarkInfo%s, BenchmarkInfo%sTopics, %d, sdv_benchmark_benchmark_info%s_publish, ctx.clone());" % (
            prot_name, prot_name, ds, rs_fn_name
        ))

    out = publisher_latency_template.replace("//<CALLBACKS>", "\n".join(callbacks))
    out = out.replace("//<RUN_BLOCK>", "\n".join(runs))
    f.write(out)

with open("src/pubsub_latency/subscriber.rs", "w") as f:
    callbacks = []

    for ds in data_sizes:
        rs_name = rust_name(ds)
        prot_name = proto_name(ds)
        rs_fn_name = rust_fn_name(ds)

        callbacks.append("        sdv_benchmark_benchmark_info%s_cb: callback_for!(BenchmarkInfo%sTopics, BenchmarkInfo%s, service.clone(), sdv_benchmark_benchmark_info%s_publish)," % (
            rs_fn_name, prot_name, prot_name, rs_fn_name
        ))

    out = subscriber_latency_template.replace("//<CALLBACKS>", "\n".join(callbacks))
    f.write(out)
