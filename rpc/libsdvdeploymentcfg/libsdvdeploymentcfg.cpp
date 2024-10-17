// Copyright 2023 Google LLC

#include <libsdvdeploymentcfg/libsdvdeploymentcfg.h>

#include <json/json.h>

#include <fstream>
#include <map>
#include <mutex>

// TODO(b/270471425): describe json format

namespace android::sdv::deploymentcfg {

static std::map<std::string, Service> serviceConfigs;
std::once_flag flag;

static std::string_view sdvConfigFile =
    "/etc/sdv_service_config/deployment_configuration.json";

void setServiceConfigFile(std::string_view configFile) {
    sdvConfigFile = configFile;
}

static Service readVmService(Json::Value service) {
    Service vmService;

    vmService.fqin = service["fqin"].asString();
    vmService.port = service["port"].asInt();

    return vmService;
}

std::vector<VmConfig> getAllVmsConfig() {
    std::string sdvConfigFileStr(sdvConfigFile);
    std::ifstream file(sdvConfigFileStr);
    Json::Value jsonConfig;
    file >> jsonConfig;
    std::vector<VmConfig> vmConfigs;

    for (const auto& vm: jsonConfig) {
        VmConfig vmConfig;
        vmConfig.cid = vm["CID"].asInt();
        for (const auto& service: vm["Services"]) {
            vmConfig.services.push_back(readVmService(service));
        }
        vmConfigs.push_back(vmConfig);
    }
    return vmConfigs;
}

static void lazyLoadConfig() {
    std::call_once(flag, [](){
        std::vector<VmConfig> vmConfigs = getAllVmsConfig();
        for (const auto& vmConfig: vmConfigs) {
            for (const auto& service: vmConfig.services) {
                serviceConfigs.insert({service.fqin, service});
            }
        }
    });
}

std::optional<Service> getServiceConfig(std::string_view fqin) {
    lazyLoadConfig();
    if (auto entry = serviceConfigs.find(std::string(fqin)); entry != serviceConfigs.end()) {
        return entry->second;
    }
    return std::nullopt;
}

}  // namespace android::sdv::deploymentcfg
