// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Sample that shows how to render a V4L2 camera.
//!
//! NOT FOR PRODUCTION USE

use core::mem::size_of;

use gl_bindgen::{GLint, GLubyte, GLuint, GLushort};
use std::ffi::CStr;

// This is creating a buffer of 4 vertices and 4 texture coordinates,
// which describe a texture-mapped square, to be displayed onscreen.
const VERTICES: [f32; 20] = [
    -1.0, 1.0, 0.0, 0.0, 1.0, -1.0, -1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0,
    1.0, 1.0,
];

// These are indices which refer to positions in the VERTICES array, ordered
// such that they describe two triangles that form a 2d square onscreen
const INDICES: [GLushort; 6] = [0, 1, 2, 0, 2, 3];

// The vertex shader here is very simplified, as the
// display will be 2d, no transformation is really necessary.
// This sample will put vertices onscreen exactly where the source data
// specifies, untransformed.
const VERT_SHADER: &CStr = c"
    attribute vec4 a_position;
    attribute vec2 a_texCoord;
    varying vec2 v_texCoord;
    void main()
    {
        gl_Position = a_position;
        v_texCoord = a_texCoord;
    }
";

// This a simplified fragment shader that converts input pixels in V4L2_PIX_FMT_BGRX32 format
// into V4L2_PIX_FMT_ABGR32, which is equivalent to the format that is specified by the
// combination of GL_RGBA and GL_UNSIGNED_BYTE (see glTexImage2D below).
//
// Please note that, because this assumes the input format, it may reproduce colors incorrectly if
// the input format is other than V4L2_PIX_FMT_BGRX32.
const FRAG_SHADER: &CStr = c"
    precision mediump float;
    varying vec2 v_texCoord;
    uniform sampler2D s_texture;
    void main()
    {
        // (byte0)               (byte3)     (byte0)               (byte3)
        // +------+------+------+------+     +------+------+------+------+
        // | X/A  | B    | G    | R    |  => | B    | G    | R    | A    |
        // +------+------+------+------+     +------+------+------+------+
        vec4 pixel = texture2D(s_texture, v_texCoord);
        gl_FragColor = vec4(pixel.g, pixel.b, pixel.a, pixel.r);
    }
";

// We're using named shader variables here (rather than builtins)
// to support broader range of GLES API versions
const VAR_A_POSITION: &CStr = c"a_position";
const VAR_A_TEXCOORD: &CStr = c"a_texCoord";
const VAR_S_TEXTURE: &CStr = c"s_texture";

// Encapsulation here of all state which needs to be tracked between frames
struct UserData {
    // path to V4L2 device that we will open for rendering
    device_name: String,
    program_object: GLuint,
    position_loc: GLint,
    tex_coord_loc: GLint,
    sampler_loc: GLint,
    texture_id: GLuint,
    v4l2_session_handle: u64,
    image_width: i32,
    image_height: i32,
    // This will store array of pixels containing
    // frame of video data for rendering onscreen.
    // The contained data will be copied to a GL texture
    // surface every frame.
    pixels: Vec<GLubyte>,
}

impl UserData {
    pub fn new() -> Self {
        UserData {
            device_name: "/dev/video0".to_string(),
            program_object: 0,
            position_loc: -1,
            tex_coord_loc: -1,
            sampler_loc: -1,
            texture_id: 0,
            v4l2_session_handle: 0,
            pixels: vec![],

            // Hardcoding size of camera image to start,
            // These value will be changed if v4l2 API forces
            // another size.
            image_width: 640,
            image_height: 480,
        }
    }
}

impl Drop for UserData {
    fn drop(&mut self) {
        // SAFETY: values are checked prior to all glDelete*
        // to guarantee validity deletion
        unsafe {
            if self.program_object != 0 {
                gl_bindgen::glDeleteProgram(self.program_object);
                println!("Program object cleaned up.");
            }
            if self.texture_id != 0 {
                gl_bindgen::glDeleteTextures(1, &self.texture_id);
                println!("Texture handle cleaned up.");
            }
        }
    }
}

// Converts the pixels array into GL Texture that is ready for rendering.
// The caller has to delete returned texture ID with glDeleteTextures.
fn create_simple_texture_2d(user_data: &mut UserData) {
    // Texture object handle
    let mut texture_id: GLuint = 0;

    // Use tightly packed data
    // SAFETY: Expects that the texture data is byte-aligned to be rendered
    // properly. We hardcoded this into pixels array so it is guaranteed.
    unsafe {
        gl_bindgen::glPixelStorei(gl_bindgen::GL_UNPACK_ALIGNMENT, 1);
    }

    // Generate a texture object
    // SAFETY: texture_id is a pointer to a single element, matching the `n` argument.
    unsafe {
        gl_bindgen::glGenTextures(1, &mut texture_id);
    }

    // Bind the texture object
    // SAFETY: glBindTexture expects a valid texture_id, in this case
    // this is guaranteed by glGenTextures above, which is documented to only fail
    // if a negative value of `n` is passed (which is not true in our case).
    unsafe {
        gl_bindgen::glBindTexture(gl_bindgen::GL_TEXTURE_2D, texture_id);
    }
    user_data.texture_id = texture_id;

    update_texture(user_data);

    // SAFETY: No MipMapping is used so we are minimizing
    // needing any additional surface preparation for valid
    // rendering, by using GL_NEAREST
    unsafe {
        // Set the filtering mode
        gl_bindgen::glTexParameteri(
            gl_bindgen::GL_TEXTURE_2D,
            gl_bindgen::GL_TEXTURE_MIN_FILTER,
            gl_bindgen::GL_NEAREST as i32,
        );

        gl_bindgen::glTexParameteri(
            gl_bindgen::GL_TEXTURE_2D,
            gl_bindgen::GL_TEXTURE_MAG_FILTER,
            gl_bindgen::GL_NEAREST as i32,
        );
    }
}

fn update_texture(user_data: &mut UserData) {
    // SAFETY: several calls into C apis for GL necessary here
    unsafe {
        gl_bindgen::glActiveTexture(gl_bindgen::GL_TEXTURE0);
        gl_bindgen::glBindTexture(gl_bindgen::GL_TEXTURE_2D, user_data.texture_id);
        gl_bindgen::glTexImage2D(
            gl_bindgen::GL_TEXTURE_2D,
            0,
            gl_bindgen::GL_RGBA as i32,
            user_data.image_width,
            user_data.image_height,
            0,
            gl_bindgen::GL_RGBA,
            gl_bindgen::GL_UNSIGNED_BYTE,
            user_data.pixels.as_mut_ptr().cast(),
        );
    }
}

fn update_pixels(user_data: &mut UserData) {
    let mut frame_data_size = 0_i32;

    let mut frame_data = std::ptr::null_mut();

    // SAFETY: v4l2 API initialized and verified before v4l2_read_frame
    let result = unsafe {
        v4l2utils::v4l2_read_frame(
            user_data.v4l2_session_handle,
            &mut frame_data,
            &mut frame_data_size,
        )
    };

    if result != v4l2utils::V4L2_RESULT_FAILURE {
        let dst_ptr = user_data.pixels.as_mut_ptr();
        let src_ptr = frame_data;
        // SAFETY: dst_ptr, src_ptr and frame_data_size have been initialized prior.
        unsafe {
            std::ptr::copy_nonoverlapping(
                src_ptr,
                dst_ptr.cast(),
                frame_data_size.try_into().unwrap(),
            );
        }
    }

    update_texture(user_data);
}

impl renderlib::SampleHelper for UserData {
    fn init(&mut self) -> Result<(), String> {
        println!("hello from init_gl");

        // SAFETY: No preconditions necessary, return value is
        // validated for any error.
        unsafe {
            // First we'll initialize the v4l2 device, as the init process may trigger a change
            // in the camera image size, and this result is needed for GL surface initialization
            let c_string: std::ffi::CString =
                std::ffi::CString::new(self.device_name.as_str()).unwrap();
            let c_str: &CStr = c_string.as_c_str();
            self.v4l2_session_handle = v4l2utils::v4l2_init_capture(
                c_str.as_ptr().cast(),
                v4l2utils::V4L2_IO_METHOD_READ,
                &mut self.image_width as *mut i32,
                &mut self.image_height as *mut i32,
            );
        }

        if self.v4l2_session_handle == v4l2utils::V4L2_RESULT_FAILURE.into() {
            return Err("Failed to initialize V4L2 device".to_string());
        }

        println!(
            "v4l2 camera was initialized using dimensions {} x {}",
            self.image_width, self.image_height
        );

        self.pixels.resize(((self.image_height * self.image_width) * 4).try_into().unwrap(), 0);

        // Load the shaders and get a linked program object
        self.program_object =
            samplelibgl::load_program(VERT_SHADER, FRAG_SHADER).expect("Invalid program");

        // Get the attribute locations
        // SAFETY: program_object was created by a successful `load_program` call.
        unsafe {
            self.position_loc = gl_bindgen::glGetAttribLocation(
                self.program_object,
                VAR_A_POSITION.as_ptr().cast(),
            );

            if self.position_loc == -1 {
                return Err("self.position_loc == -1".to_string());
            }

            self.tex_coord_loc = gl_bindgen::glGetAttribLocation(
                self.program_object,
                VAR_A_TEXCOORD.as_ptr().cast(),
            );

            if self.tex_coord_loc == -1 {
                return Err("self.tex_coord_loc == -1".to_string());
            }

            // Get the sampler location
            self.sampler_loc = gl_bindgen::glGetUniformLocation(
                self.program_object,
                VAR_S_TEXTURE.as_ptr().cast(),
            );

            if self.sampler_loc == -1 {
                return Err("self.sampler_loc == -1".to_string());
            }
        }

        // Load the texture
        create_simple_texture_2d(self);

        // SAFETY: glClearColor does not have preconditions.
        unsafe {
            gl_bindgen::glClearColor(0.0, 0.0, 0.0, 0.0);
        }

        Ok(())
    }

    fn render_frame(&mut self, _display: u32, _frame_idx: i32) {
        update_pixels(self);

        // SAFETY:
        // * `glViewport` does not have preconditions.
        // * `GL_COLOR_BUFFER_BIT` is documented to be a valid argument for `glClear`.
        unsafe {
            // Set the viewport
            gl_bindgen::glViewport(0, 0, 1920, 1080);

            // Clear the color buffer
            gl_bindgen::glClear(gl_bindgen::GL_COLOR_BUFFER_BIT);
        }
        // Use the program object
        // SAFETY: program_object was created by a successful `load_program` call.
        unsafe {
            gl_bindgen::glUseProgram(self.program_object);
        }

        // SAFETY: VERTICES buffer and position_loc/tex_coord_loc
        // will need to be initialized and of the correct sizes.
        // We enforce this by
        // hardcoding the VERTICES buffer as a const, and *_loc
        // is validated within init_gl before this code executes.
        unsafe {
            // Load the vertex position
            gl_bindgen::glVertexAttribPointer(
                self.position_loc as u32,
                3,
                gl_bindgen::GL_FLOAT,
                gl_bindgen::GL_FALSE as u8,
                (5 * size_of::<f32>()) as i32,
                VERTICES.as_ptr() as *const std::ffi::c_void,
            );

            // Load the texture coordinate
            gl_bindgen::glVertexAttribPointer(
                self.tex_coord_loc as u32,
                2,
                gl_bindgen::GL_FLOAT,
                gl_bindgen::GL_FALSE as u8,
                (5 * size_of::<f32>()) as i32,
                VERTICES.as_ptr().offset(3) as *const std::ffi::c_void,
            );
        }

        // SAFETY: Subsequent calls to GL drawing methods will need these self
        // variables initialized. We enforce this via init_gl above.
        unsafe {
            gl_bindgen::glEnableVertexAttribArray(self.position_loc as u32);
            gl_bindgen::glEnableVertexAttribArray(self.tex_coord_loc as u32);
        }
        // Bind the texture
        // SAFETY: These two calls should happen in order to setup the texture unit
        unsafe {
            gl_bindgen::glActiveTexture(gl_bindgen::GL_TEXTURE0);
            gl_bindgen::glBindTexture(gl_bindgen::GL_TEXTURE_2D, self.texture_id);
        }

        // Set the sampler texture unit to 0
        // SAFETY: We've hardcoded the shader program to contain this variable, as well
        // as validate init via init_gl to ensure preconditions are met here.
        unsafe {
            gl_bindgen::glUniform1i(self.sampler_loc, 0);
        }

        // SAFETY: The call expects buffer of the correct size, which we've hardcoded
        // as a const to be guaranteed.
        unsafe {
            gl_bindgen::glDrawElements(
                gl_bindgen::GL_TRIANGLES,
                INDICES.len().try_into().unwrap(),
                gl_bindgen::GL_UNSIGNED_SHORT,
                INDICES.as_ptr().cast(),
            );
        }
    }

    fn cleanup(&mut self) {
        // SAFETY: Framework guarantees v4l2_init is called prior
        unsafe {
            v4l2utils::v4l2_stop_capture(self.v4l2_session_handle);
        }
    }
}

fn main() -> anyhow::Result<()> {
    let mut user_data = UserData::new();

    if let Some(device_name) = std::env::args().nth(1) {
        user_data.device_name = device_name;
    }

    renderlib::render_frame_helper(&mut user_data)?;

    Ok(())
}
