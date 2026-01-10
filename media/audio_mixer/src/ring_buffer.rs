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

/// Fixed size ring buffer storing raw bytes.
///
/// Similar to VecDeque, but never reallocates and never moves its contents around the underlying
/// storage.
///
/// Note that the "no moves ever" approach means it's possible that [RingBuffer::get] or
/// [RingBuffer::read] will not return all available on the first call.
#[derive(Clone, Debug)]
pub struct RingBuffer {
    buf: Vec<u8>,
    read_off: usize,
    avail: usize,
}

impl RingBuffer {
    /// Create a new ring buffer with given capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self { buf: vec![0u8; capacity], read_off: 0, avail: 0 }
    }

    /// Return the offset within the ring buffer at which new data should be appended.
    fn write_off(&self) -> usize {
        (self.read_off + self.avail) % self.buf.len()
    }

    /// Return number of bytes available to read.
    pub fn len(&self) -> usize {
        self.avail
    }

    /// Return maximum number of bytes that can be stored in the buffer.
    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    /// Return a slice with the contents.
    ///
    /// May return less than self.len() if unread data is not stored in a consecutive chunk of
    /// memory.
    ///
    /// Returned data remains in the buffer and can be accessed again.
    pub fn get(&self) -> &[u8] {
        let read_off_to_end = self.buf.len() - self.read_off;
        let to_read = if self.avail > read_off_to_end { read_off_to_end } else { self.avail };

        &self.buf[self.read_off..self.read_off + to_read]
    }

    /// Mark the next [size] bytes from the current read offset as consumed.
    /// If [size] is larger than capacity, mark all contents as consumed.
    pub fn advance(&mut self, size: usize) {
        let size = size.min(self.avail);
        self.read_off = (self.read_off + size) % self.buf.len();
        self.avail -= size;
    }

    /// Return the next part of data, up to [at_most] bytes in size, and mark it as consumed.
    ///
    /// May return less than [at_most] if unread data is not stored in a consecutive chunk of
    /// memory.
    pub fn read_at_most(&mut self, at_most: usize) -> &[u8] {
        let result = {
            let read_off_to_end = self.buf.len() - self.read_off;
            let to_read = self.avail.min(read_off_to_end).min(at_most);
            &self.buf[self.read_off..self.read_off + to_read]
        };
        self.read_off = (self.read_off + result.len()) % self.buf.len();
        self.avail -= result.len();
        result
    }

    /// Return the next part of data and mark it as consumed.
    ///
    /// May return less than self.len() if unread data is not stored in a consecutive chunk of
    /// memory.
    #[cfg(test)]
    pub fn read(&mut self) -> &[u8] {
        self.read_at_most(self.avail)
    }

    /// Append data to the buffer.
    ///
    /// Old data may get overwritten if the free space is insufficient.
    ///
    /// If [buf] is longer than available capacity, only the last chunk gets written.
    pub fn write(&mut self, buf: &[u8]) -> usize {
        // Truncate the input buffer if too long
        let to_write = self.buf.len().min(buf.len());
        let buf = &buf[buf.len() - to_write..];

        // Free up some space if need to override existing contents
        let free = self.buf.len() - self.avail;
        self.advance(to_write.saturating_sub(free));

        let write_off = self.write_off();
        let write_off_to_end = self.buf.len() - write_off;
        let (to_write_at_end, to_write_at_begin) = if to_write > write_off_to_end {
            (write_off_to_end, to_write - write_off_to_end)
        } else {
            (to_write, 0)
        };

        self.buf[write_off..write_off + to_write_at_end].copy_from_slice(&buf[..to_write_at_end]);
        self.buf[..to_write_at_begin]
            .copy_from_slice(&buf[to_write_at_end..to_write_at_end + to_write_at_begin]);

        self.avail += to_write;

        to_write
    }
}

#[test]
fn ring_buffer_empty_after_create() {
    let buf = RingBuffer::with_capacity(10);

    assert_eq!(buf.len(), 0);
    assert_eq!(buf.get(), &[0u8; 0]);
}

#[test]
fn ring_buffer_write_in_bounds() {
    const TEST_DATA: &[u8] = &[1, 2, 3];
    let mut buf = RingBuffer::with_capacity(10);

    buf.write(TEST_DATA);

    assert_eq!(buf.len(), 3);
    assert_eq!(buf.get(), TEST_DATA);
}

#[test]
fn ring_buffer_write_multiple_in_bounds() {
    const TEST_DATA: &[u8] = &[1, 2, 3];
    let mut buf = RingBuffer::with_capacity(10);

    buf.write(TEST_DATA);
    buf.write(TEST_DATA);
    buf.write(TEST_DATA);

    assert_eq!(buf.len(), 9);
    assert_eq!(buf.get(), &[1, 2, 3, 1, 2, 3, 1, 2, 3]);
}

#[test]
fn ring_buffer_write_out_of_bounds() {
    const TEST_DATA: &[u8] = &[1, 2, 3];
    let mut buf = RingBuffer::with_capacity(4);

    // Write in 2 chunks to force write with wrapping
    buf.write(TEST_DATA);
    buf.write(TEST_DATA);

    // Initial 1, 2 should have been overwritten, and read_off advanced past them.
    assert_eq!(buf.len(), 4);
    assert_eq!(buf.get(), &[3, 1]);
}

// TODO: advance past read_off

#[test]
fn ring_buffer_advance() {
    const TEST_DATA: &[u8] = &[1, 2, 3];
    let mut buf = RingBuffer::with_capacity(10);
    buf.write(TEST_DATA);

    buf.advance(1);

    assert_eq!(buf.len(), 2);
    assert_eq!(buf.get(), &TEST_DATA[1..]);
}

#[test]
fn ring_buffer_advance_too_much() {
    const TEST_DATA: &[u8] = &[1, 2, 3];
    let mut buf = RingBuffer::with_capacity(10);
    buf.write(TEST_DATA);

    buf.advance(5);

    assert_eq!(buf.len(), 0);
    assert_eq!(buf.get(), &[0u8; 0]);
}

#[test]
fn ring_buffer_advance_empty() {
    let mut buf = RingBuffer::with_capacity(10);

    buf.advance(5);

    assert_eq!(buf.len(), 0);
    assert_eq!(buf.get(), &[0u8; 0]);
}

#[test]
fn ring_buffer_read_empty() {
    let mut buf = RingBuffer::with_capacity(10);

    assert_eq!(buf.read(), &[0u8; 0]);
    assert_eq!(buf.len(), 0);
    assert_eq!(buf.get(), &[0u8; 0]);
}

#[test]
fn ring_buffer_read_contiguous() {
    const TEST_DATA: &[u8] = &[1, 2, 3];
    let mut buf = RingBuffer::with_capacity(10);
    buf.write(TEST_DATA);

    assert_eq!(buf.read(), TEST_DATA);
    assert_eq!(buf.len(), 0);
    assert_eq!(buf.get(), &[0u8; 0]);
}

#[test]
fn ring_buffer_read_non_contiguous() {
    const TEST_DATA: &[u8] = &[0, 1, 2, 3, 4, 5];
    let mut buf = RingBuffer::with_capacity(5);
    // Write in 2 chunks to force write with wrapping
    buf.write(&TEST_DATA[..3]);
    buf.write(&TEST_DATA[3..]);

    assert_eq!(buf.read(), &TEST_DATA[1..5]);
    assert_eq!(buf.read(), &TEST_DATA[5..]);
    assert_eq!(buf.len(), 0);
    assert_eq!(buf.get(), &[0u8; 0]);
}
