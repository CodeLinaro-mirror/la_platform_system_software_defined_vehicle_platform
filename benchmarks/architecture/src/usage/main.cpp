/*
 * Copyright (C) 2026 The Android Open Source Project
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/sysinfo.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

#include <algorithm>
#include <vector>

typedef uint32_t u32;
typedef uint64_t u64;
typedef int32_t s32;
typedef int64_t s64;

struct ProcessStats {
    // bytes of physical memory used
    u64 phys_mem;
    // bytes of virtual memory used
    u64 virt_mem;
    // number of clock ticks the process was scheduled in user+kernel mode
    u64 cpu_time;
    // process state. Refer to man page for the meaning of different states
    char state;
};

// Don't change order
enum {
    SUMMARY_MIN = 0,
    SUMMARY_Q1,
    SUMMARY_MEDIAN,
    SUMMARY_Q3,
    SUMMARY_MAX,
    SUMMARY_MEAN,
    SUMMARY_COUNT
};

struct UsageSummary {
    // cpu usage as a percentage
    double cpu_usage[SUMMARY_COUNT];
    // physical memory as a percentage of total available physical memory
    double mem_usage[SUMMARY_COUNT];
    // physical memory in bytes
    u64 mem[SUMMARY_COUNT];
};

static volatile sig_atomic_t g_stop = 0;
static pid_t g_child_pid = 0;

static u64 get_total_memory() {
    struct sysinfo info;
    sysinfo(&info);
    return info.totalram;
}

static void format_bytes_csv(u64 bytes, char* buffer, int buffer_size) {
    if (bytes > (1 << 30)) {
        snprintf(buffer, buffer_size, "%.3fgb", bytes / double(1 << 30));
    } else if (bytes > (1 << 20)) {
        snprintf(buffer, buffer_size, "%.3fmb", bytes / double(1 << 20));
    } else if (bytes > (1 << 10)) {
        snprintf(buffer, buffer_size, "%.3fkb", bytes / double(1 << 10));
    } else {
        snprintf(buffer, buffer_size, "%lub", bytes);
    }
}

static void format_bytes_terminal(u64 bytes, char* buffer, int buffer_size) {
    if (bytes > (1 << 30)) {
        snprintf(buffer, buffer_size, "%6.3fgb", bytes / double(1 << 30));
    } else if (bytes > (1 << 20)) {
        snprintf(buffer, buffer_size, "%6.3fmb", bytes / double(1 << 20));
    } else if (bytes > (1 << 10)) {
        snprintf(buffer, buffer_size, "%6.3fkb", bytes / double(1 << 10));
    } else {
        snprintf(buffer, buffer_size, "%7lub", bytes);
    }
}

static ProcessStats get_process_stats(pid_t pid) {
    ProcessStats result = {};

    char path[256];
    snprintf(path, sizeof(path), "/proc/%d/stat", pid);

    u64 utime, stime;
    u64 vsize;
    s64 rss;
    char state;

    FILE* f = fopen(path, "r");
    if (!f) {
        perror("fopen()");
        exit(1);
    }
    fscanf(f,
           "%*d %*s %c %*d %*d %*d %*d %*d %*u %*lu %*lu %*lu %*lu %lu %lu %*ld %*ld %*ld %*ld "
           "%*ld %*ld %*llu %lu %ld",
           &state, &utime, &stime, &vsize, &rss);
    fclose(f);

    u64 page_size = sysconf(_SC_PAGE_SIZE);

    result.phys_mem = rss * page_size;
    result.virt_mem = vsize;
    result.cpu_time = utime + stime;
    result.state = state;

    return result;
}

static UsageSummary summarize_history(std::vector<double>& cpu_usage_history,
                                      std::vector<u64>& mem_usage_history) {
    UsageSummary summary = {};

    u64 total_mem = get_total_memory();

    std::ranges::sort(cpu_usage_history);
    std::ranges::sort(mem_usage_history);

    u64 count = cpu_usage_history.size();

    double sum_cpu_usage = 0;
    double sum_mem_usage = 0;
    u64 sum_mem = 0;

    for (u64 i = 0; i < count; ++i) {
        sum_cpu_usage += cpu_usage_history[i];
        sum_mem_usage += (double(mem_usage_history[i]) / total_mem) * 100;
        sum_mem += mem_usage_history[i];
    }

    double mean_cpu_usage = sum_cpu_usage / count;
    double mean_mem_usage = sum_mem_usage / count;
    u64 mean_mem = sum_mem / count;

    summary.cpu_usage[SUMMARY_MEAN] = mean_cpu_usage;
    summary.mem_usage[SUMMARY_MEAN] = mean_mem_usage;
    summary.mem[SUMMARY_MEAN] = mean_mem;

    // calculate min, 1st quartile, median, 3rd quartile and max.
    for (int i = 0; i < 5; ++i) {
        double cpu_usage = cpu_usage_history[i * (count - 1) / 4];
        summary.cpu_usage[i] = cpu_usage;

        u64 mem_val = mem_usage_history[i * (count - 1) / 4];
        double mem_usage = (mem_val / double(total_mem)) * 100;
        summary.mem_usage[i] = mem_usage;

        summary.mem[i] = mem_val;
    }

    return summary;
}

static void print_summary_to_terminal(UsageSummary summary) {
    putc('\n', stdout);
    puts("┌────────┬──────────┬──────────┬──────────┬──────────┬──────────┬──────────┐");
    puts("│  Stat  │   Min    │    Q1    │  Median  │    Q3    │   Max    │   Mean   │");
    puts("├────────┼──────────┼──────────┼──────────┼──────────┼──────────┼──────────┤");

    double* cu = summary.cpu_usage;
    double* mu = summary.mem_usage;

    printf("│ CPU %%  │ %8.2f │ %8.2f │ %8.2f │ %8.2f │ %8.2f │ %8.3f │\n", cu[0], cu[1], cu[2],
           cu[3], cu[4], cu[5]);
    printf("│ Mem %%  │ %8.2f │ %8.2f │ %8.2f │ %8.2f │ %8.2f │ %8.3f │\n", mu[0], mu[1], mu[2],
           mu[3], mu[4], mu[5]);

    printf("│ Mem    │");
    for (int i = 0; i < SUMMARY_COUNT; ++i) {
        u64 val = summary.mem[i];
        char buf[128];
        format_bytes_terminal(val, buf, sizeof(buf));

        printf(" %.8s │", buf);
    }
    putc('\n', stdout);
}

static void print_history_to_csv(std::vector<double>& cpu_usage_history,
                                 std::vector<u64>& mem_usage_history, FILE* f) {
    fprintf(f, "Time,CPU usage %%,Mem usage %%,Mem,\n");

    u64 total_mem = get_total_memory();

    for (u64 i = 0; i < cpu_usage_history.size(); ++i) {
        double mem_usage = (mem_usage_history[i] / double(total_mem)) * 100;
        double cpu_usage = cpu_usage_history[i];

        fprintf(f, "%lu,%f,%f,%lu,\n", i, cpu_usage, mem_usage, mem_usage_history[i]);
    }
}

static void print_summary_to_csv(UsageSummary summary, FILE* f) {
    fprintf(f, ",min,q1,med,q2,max,mean,\n");
    fprintf(f, "CPU usage,");
    for (int i = 0; i < SUMMARY_COUNT; ++i) {
        double usage = summary.cpu_usage[i];
        fprintf(f, "%.3f%%,", usage);
    }

    fprintf(f, "\nMem usage,");
    for (int i = 0; i < SUMMARY_COUNT; ++i) {
        double usage = summary.mem_usage[i];
        fprintf(f, "%.3f%%,", usage);
    }

    fprintf(f, "\nMem,");
    for (int i = 0; i < SUMMARY_COUNT; ++i) {
        u64 val = summary.mem[i];
        char buf[128];
        format_bytes_csv(val, buf, sizeof(buf));
        fprintf(f, "%s,", buf);
    }
}

static void signal_handler(int /* signum */) {
    g_stop = 1;

    if (g_child_pid > 0) {
        kill(g_child_pid, SIGTERM);
    }
}

int main(int argc, char** argv) {
    int opt;
    char* output_file = 0;
    char* history_file = 0;
    int to_terminal = 0;
    int live_output = 0;

    while ((opt = getopt(argc, argv, "ho:b:tl")) != -1) {
        switch (opt) {
            case 'h':
                printf("Usage: %s [-h] [-o output_file] [-b history_file] [-t] program [program "
                       "args]\n",
                       argv[0]);
                puts("Options:");
                puts("  -h      Display this help message");
                puts("  -o file  Specify the output file for the summary");
                puts("  -b file  Specify the output file for the history");
                puts("  -t      Output summary to the terminal (default: false)");
                puts("  -l      Output history to the terminal while running (default: false)");
                return 0;
            case 'o':
                output_file = optarg;
                break;
            case 'b':
                history_file = optarg;
                break;
            case 't':
                to_terminal = 1;
                break;
            case 'l':
                live_output = 1;
                break;
            default:
                fprintf(stderr,
                        "Usage: %s [-h] [-o output_file] [-b history_file] [-t] [-l] program "
                        "[program "
                        "args]\n",
                        argv[0]);
                return 1;
        }
    }

    if (optind >= argc) {
        fprintf(stderr, "Error: No program name specified.\n");
        return 1;
    }

    char* program_name = argv[optind];
    char** program_args = &argv[optind];

    signal(SIGINT, signal_handler);

    std::vector<double> cpu_usage_history;
    std::vector<u64> mem_usage_history;
    cpu_usage_history.reserve(4096);
    mem_usage_history.reserve(4096);

    u64 sample = 0;
    u64 last_time_time = 0;

    pid_t pid = fork();
    g_child_pid = pid;

    if (pid == -1) {
        perror("fork()");
        exit(1);
    } else if (pid == 0) {
        execvp(program_name, program_args);
        perror("execvp()");
        exit(1);
    } else {
        while (!g_stop) {
            pid_t result = waitpid(pid, NULL, WNOHANG);
            if (result == -1) {
                perror("waitpid()");
                exit(1);
            } else if (result > 0) {
                break;
            }

            // skip first sample because usually nothing happens yet then we get always minimum
            // usage=0
            if (sample == 0) {
                sample++;
                sleep(1);
                continue;
            }

            u64 clock_ticks_per_second = sysconf(_SC_CLK_TCK);
            u64 total_physical_memory = get_total_memory();

            ProcessStats stats = get_process_stats(pid);

            u64 cpu_time = stats.cpu_time - last_time_time;
            last_time_time = stats.cpu_time;

            double cpu_usage = (cpu_time / double(clock_ticks_per_second)) * 100.0;
            double mem_usage = (stats.phys_mem / double(total_physical_memory)) * 100.0;

            cpu_usage_history.push_back(cpu_usage);
            mem_usage_history.push_back(stats.phys_mem);

            if (live_output) {
                char pbuf[128];
                char vbuf[128];
                format_bytes_terminal(stats.phys_mem, pbuf, sizeof(pbuf));
                format_bytes_terminal(stats.virt_mem, vbuf, sizeof(vbuf));

                printf("CPU State: %c, %s phys mem, %s virt mem, %.3f%% mem usage, %d%% cpu "
                       "usage\n",
                       stats.state, pbuf, vbuf, mem_usage, int(cpu_usage));
            }

            sample++;
            sleep(1);
        }

        // do this before summary because summary reorders history
        if (history_file) {
            FILE* f = fopen(history_file, "w");
            if (!f) {
                perror("fopen()");
                return 1;
            }

            print_history_to_csv(cpu_usage_history, mem_usage_history, f);
            fclose(f);
        }

        UsageSummary summary = summarize_history(cpu_usage_history, mem_usage_history);
        if (to_terminal) {
            print_summary_to_terminal(summary);
        }

        if (output_file) {
            FILE* f = fopen(output_file, "w");
            if (!f) {
                perror("fopen()");
                return 1;
            }

            print_summary_to_csv(summary, f);
            fclose(f);
        }
    }

    return 0;
}
