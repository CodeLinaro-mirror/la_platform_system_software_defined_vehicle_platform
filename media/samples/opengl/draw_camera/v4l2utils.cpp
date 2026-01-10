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

/*
 * NOTE: This source code file is intended for demonstration purposes only.
 *       it is neither an optimized nor complete V4L2 camera integration API.
 *
 * The implementation here uses a simplified adaptation of the V4L2 reference capture sample
 * at: https://www.kernel.org/doc/html/v6.1/userspace-api/media/v4l/capture.c.html
 *
 * Please consult the above documentation, it should be
 * adapted for use appropriately for a production implementation. This code serves as
 * a demonstration and proof-of-concept only for SDV Media V4L2 development.
 *
 * This is intended for consumption as a Rust crate within SDV Media sample only.
 * Some changes were made for C++ conventions, and efforts made to also provide C ABI
 * exports for compatibility with Rust linkage.
 */

#include <android-base/file.h>
#include <linux/videodev2.h>
#include <log/log.h>

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

#include <cstring>
#include <iostream>
#include <map>
#include <vector>

extern "C" {
#include "v4l2utils.h"
}

using namespace std;
using ::android::base::unique_fd;

// Used for clearing out memory for consistency
#define CLEAR(x) memset(&(x), 0, sizeof(x))

// One or more of these will store camera frames. If necessary
// this API allocates and cleans up resources used.
struct buffer {
    void* start;
    size_t length;
};

// Logs errno style errors with a tag string for help debugging
static void log_errno_tag(const char* tag) {
    ALOGE("%s error: %s\n", tag, strerror(errno));
}

// Used to communicate with the V4L2 device. For more detail please see:
// https://www.kernel.org/doc/html/v6.1/driver-api/media/v4l2-controls.html
int xioctl(int fh, int request, void* arg) {
    int r;

    do {
        r = ioctl(fh, request, arg);
    } while (-1 == r && EINTR == errno);

    return r;
}

// This is an internal-only class to encapsulate all state for a single
// V4L2 camera session.  Multiple sessions (cameras) can be utilized
// in a single process - however caution should be used as code here is
// not thread safe.
class V4L2Session {
    // The device path to the V4L2 camera to be read from
    string _dev_name = "/dev/video0";

    // The method to be used to read the camera. See V4L2_IO_METHOD enum
    enum V4L2_IO_METHOD _io = MMAP;

    // The file descriptor of the V4L2 device for this session
    unique_fd _fd;

    // Buffers for transferring camera frames for this session
    buffer* _buffers = 0;

    // Indicates the number of buffers used in this session. The V4L2 driver
    // can indicate a number of buffers for use, this is stored here.
    unsigned int _num_buffers;

    // Whether to 'ask' the V4L2 driver for a certain format
    // of camera buffer. By default we do not do this, and take
    // the format default used by device.  Set this to nonzero for demonstration
    // of how to request a specific format.
    bool _force_format = false;

    // After a successful frame read, this contains pointer to the camera frame data
    const void* _frame_data = 0;
    // Size of the currently read camera frame
    int _frame_size;
    // Format of the V4L2 device being used in this session.
    struct v4l2_format _fmt;

    // Replaced calloc/malloc from reference implementation with stlalloc below,
    // So cleanup is guaranteed for allocated memory.
    std::vector<std::vector<char>> _stlallocs;
    void* stlalloc(unsigned long size) {
        _stlallocs.push_back(std::vector<char>());
        _stlallocs.back().resize(size);
        return _stlallocs.back().data();
    }

    // All read modes call this universally to store a frame data reference.
    void process_image(const void* p, int size) {
        this->_frame_data = p;
        this->_frame_size = size;
    }

    // Reads one frame of camera data if it exists. It may return FAILURE but this is not
    // fatal, as a camera may not have data to read temporarily, but the session is valid.
    V4L2_RESULT read_frame() {
        struct v4l2_buffer buf;

        switch (this->_io) {
            case READ:
                if (-1 ==
                    read(this->_fd.get(), this->_buffers[0].start, this->_buffers[0].length)) {
                    switch (errno) {
                        case EAGAIN:
                            return FAILURE;

                        case EIO:
                            // Could ignore EIO, see spec.
                            // fall through

                        default:
                            log_errno_tag("read");
                            return FAILURE;
                    }
                }

                process_image(this->_buffers[0].start, this->_buffers[0].length);
                break;

            case MMAP:
                CLEAR(buf);

                buf.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
                buf.memory = V4L2_MEMORY_MMAP;

                if (-1 == xioctl(this->_fd.get(), VIDIOC_DQBUF, &buf)) {
                    switch (errno) {
                        case EAGAIN:
                            return FAILURE;

                        case EIO:
                            // Could ignore EIO, see spec.
                            // fall through

                        default:
                            log_errno_tag("VIDIOC_DQBUF");
                            return FAILURE;
                    }
                }

                process_image(this->_buffers[buf.index].start, buf.bytesused);

                if (-1 == xioctl(this->_fd.get(), VIDIOC_QBUF, &buf)) {
                    log_errno_tag("VIDIOC_QBUF");
                    return FAILURE;
                }
                break;

            case USERPTR:
                CLEAR(buf);

                buf.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
                buf.memory = V4L2_MEMORY_USERPTR;

                if (-1 == xioctl(this->_fd.get(), VIDIOC_DQBUF, &buf)) {
                    switch (errno) {
                        case EAGAIN:
                            return FAILURE;

                        case EIO:
                            // Could ignore EIO, see spec.
                            // fall through

                        default:
                            log_errno_tag("VIDIOC_DQBUF");
                            return FAILURE;
                    }
                }
                unsigned int i;
                for (i = 0; i < this->_num_buffers; ++i)
                    if (buf.m.userptr == (unsigned long)this->_buffers[i].start &&
                        buf.length == this->_buffers[i].length)
                        break;

                process_image((void*)buf.m.userptr, buf.bytesused);

                if (-1 == xioctl(this->_fd.get(), VIDIOC_QBUF, &buf)) {
                    log_errno_tag("VIDIOC_QBUF");
                    return FAILURE;
                }
                break;
        }

        return SUCCESS;
    }

    V4L2_RESULT stop_capturing() {
        switch (this->_io) {
            case READ:
                // Nothing to do.
                break;

            case MMAP:
            case USERPTR:
                if (this->_fd.get() != -1) {
                    enum v4l2_buf_type type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
                    if (-1 == xioctl(this->_fd.get(), VIDIOC_STREAMOFF, &type)) {
                        log_errno_tag("VIDIOC_STREAMOFF");
                        return FAILURE;
                    }
                    break;
                }
        }
        return SUCCESS;
    }

    V4L2_RESULT start_capturing() {
        unsigned int i;
        enum v4l2_buf_type type;

        switch (this->_io) {
            case READ:
                // Nothing to do.
                break;

            case MMAP:
                for (i = 0; i < this->_num_buffers; ++i) {
                    struct v4l2_buffer buf;

                    CLEAR(buf);
                    buf.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
                    buf.memory = V4L2_MEMORY_MMAP;
                    buf.index = i;

                    if (-1 == xioctl(this->_fd.get(), VIDIOC_QBUF, &buf)) {
                        log_errno_tag("VIDIOC_QBUF");
                        return FAILURE;
                    }
                }
                type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
                if (-1 == xioctl(this->_fd.get(), VIDIOC_STREAMON, &type)) {
                    log_errno_tag("VIDIOC_STREAMON");
                    return FAILURE;
                }
                break;

            case USERPTR:
                for (i = 0; i < this->_num_buffers; ++i) {
                    struct v4l2_buffer buf;

                    CLEAR(buf);
                    buf.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
                    buf.memory = V4L2_MEMORY_USERPTR;
                    buf.index = i;
                    buf.m.userptr = (unsigned long)this->_buffers[i].start;
                    buf.length = this->_buffers[i].length;

                    if (-1 == xioctl(this->_fd.get(), VIDIOC_QBUF, &buf)) {
                        log_errno_tag("VIDIOC_QBUF");
                        return FAILURE;
                    }
                }
                type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
                if (-1 == xioctl(this->_fd.get(), VIDIOC_STREAMON, &type)) {
                    log_errno_tag("VIDIOC_STREAMON");
                    return FAILURE;
                }
                break;
        }
        ALOGI("init read success\n");
        return SUCCESS;
    }

    V4L2_RESULT uninit_device() {
        switch (this->_io) {
            case MMAP:
                for (int i = 0; i < this->_num_buffers; ++i)
                    if (-1 == munmap(this->_buffers[i].start, this->_buffers[i].length)) {
                        log_errno_tag("munmap");
                        return FAILURE;
                    }
                break;
            default:
                break;
                // Future cases (DMA, etc. may need cleanup logic here)
        }

        // Free all memory allocated in this session
        _stlallocs.clear();

        return SUCCESS;
    }

    V4L2_RESULT init_read(unsigned int buffer_size) {
        this->_buffers = (struct buffer*)stlalloc(sizeof(*this->_buffers));

        if (!this->_buffers) {
            ALOGE("Out of memory");
            return FAILURE;
        }

        this->_buffers[0].length = buffer_size;
        this->_buffers[0].start = stlalloc(buffer_size);

        if (!this->_buffers[0].start) {
            ALOGE("Out of memory");
            return FAILURE;
        }

        return SUCCESS;
    }

    V4L2_RESULT init_mmap() {
        struct v4l2_requestbuffers req;

        CLEAR(req);

        req.count = 4;
        req.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
        req.memory = V4L2_MEMORY_MMAP;

        if (-1 == xioctl(this->_fd.get(), VIDIOC_REQBUFS, &req)) {
            if (EINVAL == errno) {
                ALOGE("%s does not support "
                      "memory mapping",
                      this->_dev_name.c_str());
            } else {
                log_errno_tag("VIDIOC_REQBUFS");
            }
            return FAILURE;
        }

        if (req.count < 2) {
            ALOGE("Insufficient buffer memory on %s", this->_dev_name.c_str());
            return FAILURE;
        }

        this->_buffers = (struct buffer*)stlalloc(req.count * sizeof(*this->_buffers));

        if (!this->_buffers) {
            ALOGE("Out of memory");
            return FAILURE;
        }

        for (this->_num_buffers = 0; this->_num_buffers < req.count; ++this->_num_buffers) {
            struct v4l2_buffer buf;

            CLEAR(buf);

            buf.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
            buf.memory = V4L2_MEMORY_MMAP;
            buf.index = this->_num_buffers;

            if (-1 == xioctl(this->_fd.get(), VIDIOC_QUERYBUF, &buf)) {
                log_errno_tag("VIDIOC_QUERYBUF");
                return FAILURE;
            }

            this->_buffers[this->_num_buffers].length = buf.length;
            this->_buffers[this->_num_buffers].start = mmap(NULL,  // start anywhere
                                                            buf.length,
                                                            PROT_READ | PROT_WRITE,  // required
                                                            MAP_SHARED,              // recommended
                                                            this->_fd.get(), buf.m.offset);

            if (MAP_FAILED == this->_buffers[this->_num_buffers].start) {
                log_errno_tag("mmap");
                return FAILURE;
            }
        }
        return SUCCESS;
    }

    V4L2_RESULT init_userp(unsigned int buffer_size) {
        struct v4l2_requestbuffers req;

        CLEAR(req);

        req.count = 4;
        req.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
        req.memory = V4L2_MEMORY_USERPTR;

        if (-1 == xioctl(this->_fd.get(), VIDIOC_REQBUFS, &req)) {
            if (EINVAL == errno) {
                ALOGE("%s does not support "
                      "user pointer i/o",
                      this->_dev_name.c_str());
                return FAILURE;
            } else {
                log_errno_tag("VIDIOC_REQBUFS");
                return FAILURE;
            }
        }

        this->_buffers = (struct buffer*)stlalloc(4 * sizeof(*this->_buffers));

        if (!this->_buffers) {
            ALOGE("Out of memory");
            return FAILURE;
        }

        for (this->_num_buffers = 0; this->_num_buffers < 4; ++this->_num_buffers) {
            this->_buffers[this->_num_buffers].length = buffer_size;
            this->_buffers[this->_num_buffers].start = stlalloc(buffer_size);

            if (!this->_buffers[this->_num_buffers].start) {
                ALOGE("Out of memory");
                return FAILURE;
            }
        }
        return SUCCESS;
    }

    V4L2_RESULT init_device(int* width, int* height) {
        struct v4l2_capability cap;
        struct v4l2_cropcap cropcap;
        struct v4l2_crop crop;

        unsigned int min;

        if (-1 == xioctl(this->_fd.get(), VIDIOC_QUERYCAP, &cap)) {
            if (EINVAL == errno) {
                ALOGE("%s is not a valid V4L2 device", this->_dev_name.c_str());
            } else {
                log_errno_tag("VIDIOC_QUERYCAP");
            }
            return FAILURE;
        }

        if (!(cap.capabilities & V4L2_CAP_VIDEO_CAPTURE)) {
            ALOGE("%s is not a video capture device", this->_dev_name.c_str());
            return FAILURE;
        }

        switch (this->_io) {
            case READ:
                if (!(cap.capabilities & V4L2_CAP_READWRITE)) {
                    ALOGE("%s does not support read i/o", this->_dev_name.c_str());
                    return FAILURE;
                }
                break;

            case MMAP:
            case USERPTR:
                if (!(cap.capabilities & V4L2_CAP_STREAMING)) {
                    ALOGE("%s does not support streaming i/o", this->_dev_name.c_str());
                    return FAILURE;
                }
                break;
        }

        // Select video input, video standard and tune here.

        CLEAR(cropcap);

        cropcap.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;

        if (0 == xioctl(this->_fd.get(), VIDIOC_CROPCAP, &cropcap)) {
            crop.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
            crop.c = cropcap.defrect;  // reset to default

            if (-1 == xioctl(this->_fd.get(), VIDIOC_S_CROP, &crop)) {
                switch (errno) {
                    case EINVAL:
                        // Cropping not supported.
                        ALOGE("Error EINVAL for VIDIOC_S_CROP\n");
                        break;
                    default:
                        // Errors ignored.
                        ALOGE("Error VIDIOC_S_CROP\n");
                        break;
                }
            }
        } else {
            ALOGE("Error for VIDIOC_CROPCAP\n");
        }

        CLEAR(this->_fmt);

        this->_fmt.type = V4L2_BUF_TYPE_VIDEO_CAPTURE;
        if (this->_force_format == true) {
            this->_fmt.fmt.pix.width = *width;
            this->_fmt.fmt.pix.height = *height;
            this->_fmt.fmt.pix.pixelformat =
                    V4L2_PIX_FMT_BGRX32;  /// V4L2_PIX_FMT_BGRX32  a yuv format might be faster but
                                          /// needs ISP unit?
            this->_fmt.fmt.pix.field = V4L2_FIELD_NONE;

            /// try setting this
            ioctl(this->_fd.get(), VIDIOC_S_FMT, &this->_fmt);

            /// check what was actually set
            if (this->_fmt.fmt.pix.pixelformat != V4L2_PIX_FMT_BGRX32) {
                ALOGE("Libv4l2 didn't accept the suggested pixel format. Can't proceed.\n");
                return FAILURE;
            }
            if ((this->_fmt.fmt.pix.width != *width) || (this->_fmt.fmt.pix.height != *height)) {
                ALOGE("Warning: driver is sending image at %dx%d\n", this->_fmt.fmt.pix.width,
                      this->_fmt.fmt.pix.height);
                *width = this->_fmt.fmt.pix.width;
                *height = this->_fmt.fmt.pix.height;
            }

            ALOGI("Device accepted fourcc:  %c%c%c%c\n",  /// RX24==BGRX32
                  this->_fmt.fmt.pix.pixelformat, this->_fmt.fmt.pix.pixelformat >> 8,
                  this->_fmt.fmt.pix.pixelformat >> 16, this->_fmt.fmt.pix.pixelformat >> 24);
            ALOGI("Device accepted resolution:  %dx%d\n", this->_fmt.fmt.pix.width,
                  this->_fmt.fmt.pix.height);

            // Note VIDIOC_S_FMT may change width and height.
        } else {
            // Preserve original settings as set by v4l2-ctl for example
            if (-1 == xioctl(this->_fd.get(), VIDIOC_G_FMT, &this->_fmt)) {
                log_errno_tag("VIDIOC_G_FMT");
                return FAILURE;
            }
        }

        // Buggy driver paranoia.
        min = this->_fmt.fmt.pix.width * 2;
        if (this->_fmt.fmt.pix.bytesperline < min) this->_fmt.fmt.pix.bytesperline = min;
        min = this->_fmt.fmt.pix.bytesperline * this->_fmt.fmt.pix.height;
        if (this->_fmt.fmt.pix.sizeimage < min) this->_fmt.fmt.pix.sizeimage = min;

        switch (this->_io) {
            case READ:
                init_read(this->_fmt.fmt.pix.sizeimage);
                break;

            case MMAP:
                init_mmap();
                break;

            case USERPTR:
                init_userp(this->_fmt.fmt.pix.sizeimage);
                break;
        }
        ALOGI("init device success\n");

        return SUCCESS;
    }

    V4L2_RESULT close_device() {
        this->_fd.reset(-1);

        return SUCCESS;
    }

    V4L2_RESULT open_device() {
        struct stat st;

        if (-1 == stat(this->_dev_name.c_str(), &st)) {
            ALOGE("Cannot identify '%s': %d, %s", this->_dev_name.c_str(), errno, strerror(errno));
            return FAILURE;
        }

        if (!S_ISCHR(st.st_mode)) {
            ALOGE("%s is not valid v4l2 device", this->_dev_name.c_str());
            return FAILURE;
        }

        this->_fd = unique_fd(open(this->_dev_name.c_str(), O_RDWR | O_NONBLOCK, 0));

        if (!this->_fd.ok()) {
            ALOGE("Cannot open '%s': %d, %s\n", this->_dev_name.c_str(), errno, strerror(errno));
            return FAILURE;
        }
        ALOGI("Device open success.");
        return SUCCESS;
    }

public:
    V4L2_RESULT v4l2_init_capture(std::string device_name, V4L2_IO_METHOD io_method, int* width,
                                  int* height) {
        this->_dev_name = device_name;
        this->_io = io_method;

        this->open_device();
        this->init_device(width, height);
        this->start_capturing();

        return SUCCESS;
    }

    V4L2_RESULT v4l2_stop_capture() {
        this->stop_capturing();
        this->uninit_device();
        this->close_device();

        return SUCCESS;
    }

    V4L2_RESULT v4l2_read_frame(void** frame_data, int* frame_size) {
        if (!this->read_frame()) return FAILURE;

        *frame_data = (void*)this->_frame_data;
        *frame_size = this->_frame_size;

        return SUCCESS;
    }
    ~V4L2Session() { v4l2_stop_capture(); }
};

map<unsigned long, V4L2Session*> v4l2_sessions;
vector<std::unique_ptr<V4L2Session>> v4l2_session_list;

#define CHECK_SESSION(s, r)                                     \
    if (v4l2_sessions.count(s) == 0) {                          \
        ALOGE("Error, invalid v4l2 session handle (%lu)\n", s); \
        return r;                                               \
    }

extern "C" unsigned long v4l2_init_capture(const char* device_name, V4L2_IO_METHOD io_method,
                                           int* width, int* height) {
    V4L2Session* session = new V4L2Session;

    v4l2_session_list.push_back(std::unique_ptr<V4L2Session>(session));

    unsigned long handle = (unsigned long)session;

    v4l2_sessions[handle] = session;

    CHECK_SESSION(handle, FAILURE);
    session->v4l2_init_capture(device_name, io_method, width, height);

    return handle;
}

extern "C" V4L2_RESULT v4l2_stop_capture(unsigned long session_handle) {
    CHECK_SESSION(session_handle, FAILURE);

    V4L2Session* session = v4l2_sessions[session_handle];

    V4L2_RESULT result = session->v4l2_stop_capture();

    unsigned long handle = (unsigned long)session;

    for (std::vector<std::unique_ptr<V4L2Session>>::iterator it = v4l2_session_list.begin();
         it != v4l2_session_list.end();) {
        if ((*it).get() == session)
            it = v4l2_session_list.erase(it);
        else
            ++it;
    }

    return result;
}

extern "C" V4L2_RESULT v4l2_read_frame(unsigned long session_handle, void** frame_data,
                                       int* frame_size) {
    CHECK_SESSION(session_handle, FAILURE);

    V4L2Session* session = v4l2_sessions[session_handle];

    return session->v4l2_read_frame(frame_data, frame_size);
}
