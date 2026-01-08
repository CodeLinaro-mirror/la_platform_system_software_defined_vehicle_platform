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
 * Some changes to the reference implementation were made for C++ conventions, and
 * efforts made to also provide C ABI exports for compatibility with Rust linkage.
 *
 */

// Validates status of API calls
enum V4L2_RESULT {
    FAILURE = 0,
    SUCCESS = 1,
};

// Indicates how to read from v4l2 device
enum V4L2_IO_METHOD {
    READ,     // Use the 'file read' method (slowest, but broad support)
    MMAP,     // Use driver memory mapped buffers, if supported (fast, recommended)
    USERPTR,  // Deprecated, do not use
};

/*
 * v4l2_init_capture
 *
 * Initializes V4L2 from which to capture frames from. NOTE: currently
 * this API accepts default device format and does no conversion.
 *
 * Parameters:
 *      device_name: Path to device, ie "/dev/video0"
 *      io_method: see V4L2_IO_METHOD enum. This indicates which
 *              method is used to read from the V4L2 device.  Any
 *              resources needed for that method are internally allocated.
 *      width & height: pointer to integers. They will be read
 *              as the requested width/height of camera frame buffer.
 *              if the requested size is not supported the driver can
 *              force another size, in this case the actual width
 *              and height used will be written to these pointers. These
 *              pointers must be preallocated and not null. The values
 *              pointed to will however be overwritten.
 * Returns:
 *      If device read initialization fails this returns V4L2_RESULT::FAILURE.
 *      On success a nonzero handle value is returned, this is unique to the
 *      session.  This handle is used by all APIs to differentiate which
 *      session to operate on, in the case of multiple cameras being in use
 *      simultaneously.
 *
 */
unsigned long v4l2_init_capture(const char* device_name, enum V4L2_IO_METHOD io_method, int* width,
                                int* height);

/*
 * v4l2_stop_capture
 *
 * Stops a capture session which was started via v4l2_init_capture. It frees
 * any resources allocated for the V4L2 device opened, and requests the driver
 * to stop streaming frames.
 *
 * Parameters:
 *      session_handle: A valid handle returned from v4l2_init_capture
 *                      indicating which session is to be stopped.
 * Returns:
 *      V4L2_RESULT::FAILURE: if there was any error during operation
 *      V4L2_RESULT::SUCCESS: if the capture session was successfully stopped
 *
 */
enum V4L2_RESULT v4l2_stop_capture(unsigned long session_handle);

/*
 * v4l2_read_frame
 *
 * Reads a single frame from the V4L2 device
 *
 * Parameters:
 *      session_handle: A valid handle returned from v4l2_init_capture
 *                      indicating which session is to be read from.
 *      frame_data: This is an arbitrary pointer, it will be overwritten
 *                      to contain a pointer to data buffer containing the
 *                      camera frames. This buffer's contents should not be modified
 *                      or deleted as it is managed / deleted by this API.
 *                      This pointer cannot be null, but the value it points to
 *                      can be anything, as it will be overwritten with the address
 *                      of the allocated frame buffer.
 *      frame_size: Size of the buffer in bytes, which is returned within
 *                      frame_data param.
 * Returns:
 *      V4L2_RESULT::FAILURE: if there was any error during operation
 *      V4L2_RESULT::SUCCESS: if the capture session was successfully stopped
 *
 */
enum V4L2_RESULT v4l2_read_frame(unsigned long session_handle, void** frame_data, int* frame_size);
