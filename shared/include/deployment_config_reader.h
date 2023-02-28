#include <vector>
#include <json/json.h>

struct Service {
    std::string fqin;
    int port;
};

struct VmConfig {
    int cid;
    std::vector<Service> services;
};

void readVmService(VmConfig* vmConfig, Json::Value service);

std::vector<VmConfig> readConfig(char* configFile);
