//! Shared output recorder for byte-level terminal tests.

use std::{
    cell::RefCell,
    io::{self, Write},
    rc::Rc,
};

/// A clonable writer whose captured bytes can be read without private backend APIs.
#[derive(Clone, Default)]
pub(super) struct RecordingWriter {
    /// Captured bytes shared with the test.
    bytes: Rc<RefCell<Vec<u8>>>,
}

impl RecordingWriter {
    /// Drain captured output between frames without replacing the backend.
    pub(super) fn take(&self) -> Vec<u8> {
        std::mem::take(&mut *self.bytes.borrow_mut())
    }
}

impl Write for RecordingWriter {
    /// Record every byte supplied by the real Crossterm backend.
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes.borrow_mut().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    /// Flushing an in-memory recorder cannot fail.
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
