#include <vector>
#include <string>
#include <json/json.h>

struct Service {
    std::string fqin;
    int port;
};

struct VmConfig {
    int cid;
    std::vector<Service> services;
};

std::vector<VmConfig> readConfig(std::string configFile);
