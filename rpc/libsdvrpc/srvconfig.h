/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#include <string>
#include <string_view>
#include <variant>

namespace android::sdv::rpc::srvconfig {

struct LocalConfig {
};

struct InetConfig {
    std::string address;
    unsigned port;
};

struct VsockConfig {
    unsigned cid;  // TODO: currently Cuttlefish only supports VMADDR_CID_HOST (2)
    unsigned port;
};

// TODO: this probably should not be exclusive, rather a struct with std::optional fields
typedef std::variant<LocalConfig, InetConfig, VsockConfig> Config;

Config getServiceConfig(std::string_view fqin);

}  // namespace android::sdv::rpc::srvconfig
