/*
 * Copyright 2023 Google LLC
 */

#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace android::sdv::deploymentcfg {

struct Service {
    std::string fqin;
    unsigned port;
};

struct VmConfig {
    unsigned cid;
    std::vector<Service> services;
};

// TODO(b/270471425): implement
std::vector<VmConfig> getAllVmsConfig();
std::optional<Service> getServiceConfig(std::string_view fqin);

// TODO(b/270471425): move to the cpp file
std::vector<VmConfig> readConfig(std::string_view configFile);

}  // namespace android::sdv::deploymentcfg
