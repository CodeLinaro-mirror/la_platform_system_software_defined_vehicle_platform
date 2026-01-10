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

//! Sample that shows how to generate a texture completely from a
//! memory buffer and render it onscreen.  This helps demonstrate
//! one option for getting any arbitrary 2d image (or video frame)
//! data into a GL surface that can be then displayed onscreen.
//!
//! NOT FOR PRODUCTION USE

use core::mem::size_of;

use gl_bindgen::{GLint, GLubyte, GLuint, GLushort};
use std::ffi::CStr;

// This array defines a 2x2 Image, 3 bytes per pixel (R, G, B)
// Purpose is to show the process of how a very simple block of memory
// on the heap can be converted to a GL texture for demonstration.
//
// The concept here can be extended such that this buffer could be populated
// from any 2d image or video frame source, and the resulting Glm
// surface will be updated as needed so that it can be displayed onscreen.
const PIXELS: [GLubyte; 4 * 3] = [
    255, 0, 0, // Red
    0, 255, 0, // Green
    0, 0, 255, // Blue
    255, 255, 0, // Yellow
];

// This is creating a buffer of 4 vertices and 4 texture coordinates,
// which describe a texture-mapped square, to be displayed onscreen.
const VERTICES: [f32; 20] = [
    -0.5, 0.5, 0.0, 0.0, 0.0, // Pos & TexCoord 0
    -0.5, -0.5, 0.0, 0.0, 1.0, // Pos & TexCoord 1
    0.5, -0.5, 0.0, 1.0, 1.0, // Pos & TexCoord 2
    0.5, 0.5, 0.0, 1.0, 0.0, // Pos & TexCoord 3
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

// This a simplified fragment shader that uses source texels unmodified
// onscreen, however note that it could be modified for GPU
// accelerated format translations as well (for example converting
// RGB to BGR, etc.)
const FRAG_SHADER: &CStr = c"
    precision mediump float;
    varying vec2 v_texCoord;
    uniform sampler2D s_texture;
    void main()
    {
        gl_FragColor = texture2D(s_texture, v_texCoord);
    }
";

// We're using named shader variables here (rather than builtins)
// to support broader range of GLES API versions
const VAR_A_POSITION: &CStr = c"a_position";
const VAR_A_TEXCOORD: &CStr = c"a_texCoord";
const VAR_S_TEXTURE: &CStr = c"s_texture";

// Encapsulation here of all state which needs to be tracked between frames
struct UserData {
    program_object: GLuint,
    position_loc: GLint,
    tex_coord_loc: GLint,
    sampler_loc: GLint,
    texture_id: GLuint,
}

impl UserData {
    pub fn new() -> Self {
        UserData {
            program_object: 0,
            position_loc: -1,
            tex_coord_loc: -1,
            sampler_loc: -1,
            texture_id: 0,
        }
    }
}

impl Drop for UserData {
    fn drop(&mut self) {
        // SAFETY: values are checked prior to all glDelete*
        // to guarantee validity deletion
        unsafe {
            if self.program_object != 0 && self.program_object != gl_bindgen::GL_INVALID_VALUE {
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

// Converts the PIXELS array into GL Texture that is ready for rendering.
// The caller has to delete returned texture ID with glDeleteTextures.
fn create_simple_texture_2d() -> GLuint {
    // Texture object handle
    let mut texture_id: GLuint = 0;

    // Use tightly packed data
    // SAFETY: Expects that the texture data is byte-aligned to be rendered
    // properly. We hardcoded this into PIXELS array so it is guaranteed.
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

    // SAFETY: Image data should be preallocated per the size requested here.
    // PIXELS array has been hardcoded to guarantee this.
    unsafe {
        // Load the texture
        gl_bindgen::glTexImage2D(
            gl_bindgen::GL_TEXTURE_2D,
            0,
            gl_bindgen::GL_RGB as i32,
            2,
            2,
            0,
            gl_bindgen::GL_RGB,
            gl_bindgen::GL_UNSIGNED_BYTE,
            PIXELS.as_ptr().cast(),
        );
    }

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

    texture_id
}

impl renderlib::SampleHelper for UserData {
    fn init(&mut self) -> Result<(), String> {
        println!("hello from init_gl");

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
        self.texture_id = create_simple_texture_2d();

        // SAFETY: glClearColor does not have preconditions.
        unsafe {
            gl_bindgen::glClearColor(0.0, 0.0, 0.0, 0.0);
        }
        Ok(())
    }

    fn render_frame(&mut self, _display: u32, _frame_idx: i32) {
        // SAFETY:
        // * `glViewport` does not have preconditions.
        // * `GL_COLOR_BUFFER_BIT` is documented to be a valid argument for `glClear`.
        unsafe {
            // Set the viewport
            gl_bindgen::glViewport(0, 0, 500, 500);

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

        println!("End frame render");

        // TODO(b/339453816): This is needed temporarily to work around
        // an emulation issue to verify output. It will be removed once resolved.
        std::thread::sleep(std::time::Duration::from_millis(1000));
    }
}

fn main() -> anyhow::Result<()> {
    let mut user_data = UserData::new();

    renderlib::render_frame_helper(&mut user_data)?;

    Ok(())
}
