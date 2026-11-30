// SPDX-License-Identifier: MIT OR Apache-2.0

//! The state the camera was in when it took a picture.
//!
//! Besides how it was set, a camera records the state it was in for each
//! picture, such as how many times it had released its shutter.
//! [`CameraState`] holds these values, and
//! [`Metadata::camera_state`](crate::Metadata::camera_state) gives them
//! for a file. They are neither the camera's identity, which
//! [`Camera`](crate::Camera) holds, nor a setting the photographer made,
//! which [`CameraSettings`](crate::CameraSettings) holds.

/// The state the camera was in when it took the picture: how many times
/// it had released its shutter, and how many of those releases were its
/// mechanical shutter's.
///
/// Every value is `None` when the file does not record it or records it
/// in a way that cannot be read. Each getter says which files give it.
///
/// `CameraState::default()` is an empty one, with every value `None`. A
/// caller's tests start from it and set the values they need with the
/// `with_…` methods, such as [`with_shutter_count`](Self::with_shutter_count),
/// each named after the method that reads the value back and each
/// replacing any value set before. The `with_…` methods store each value
/// as given. `CameraState` is `Clone` and not `Copy`.
///
/// # Examples
///
/// The shutter count, where the file records one:
///
/// ```no_run
/// use raw_files::CameraFile;
///
/// # fn main() -> raw_files::Result<()> {
/// let file = CameraFile::open("photo.nef")?;
/// match file.metadata().camera_state().shutter_count() {
///     Some(count) => println!("shutter count: {count}"),
///     None => println!("no shutter count recorded"),
/// }
/// # Ok(())
/// # }
/// ```
///
/// A program's tests build one without a file:
///
/// ```
/// use raw_files::{CameraState, Metadata};
///
/// let state = CameraState::default()
///     .with_shutter_count(12_345)
///     .with_mechanical_shutter_count(10_002);
/// let metadata = Metadata::default().with_camera_state(state);
/// assert_eq!(metadata.camera_state().shutter_count(), Some(12_345));
/// assert_eq!(metadata.camera_state().mechanical_shutter_count(), Some(10_002));
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CameraState {
    pub(crate) shutter_count: Option<u32>,
    pub(crate) mechanical_shutter_count: Option<u32>,
}

impl CameraState {
    /// How many times the camera had released its shutter, mechanical or
    /// electronic, as its maker counts them.
    ///
    /// A Nikon file gives its MakerNote's ShutterCount, as recorded. Every
    /// Nikon DSLR and mirrorless body measured records it, but the D1, D1H,
    /// D1X and D100; of the Coolpix bodies, only the Coolpix A does. It
    /// counts the electronic shutter's releases too: the Z 8 and Z 9 have
    /// no other shutter.
    ///
    /// `None` where the file records no count that raw-files reads.
    pub fn shutter_count(&self) -> Option<u32> {
        self.shutter_count
    }

    /// How many times the camera's mechanical shutter had been released.
    /// A picture taken with an electronic shutter is not in this count.
    ///
    /// A Nikon file gives its MakerNote's MechanicalShutterCount, as
    /// recorded. The Z bodies, the D6, D780 and D850 and some Nikon 1
    /// bodies record it. It is 0 on the Z 8 and Z 9, which have no
    /// mechanical shutter.
    ///
    /// `None` where the file records no count that raw-files reads, as on
    /// a Nikon body that records only the
    /// [`shutter_count`](Self::shutter_count).
    pub fn mechanical_shutter_count(&self) -> Option<u32> {
        self.mechanical_shutter_count
    }

    /// Sets the shutter count, in place of any set before;
    /// [`shutter_count`](Self::shutter_count) reads it.
    #[must_use]
    pub fn with_shutter_count(mut self, count: u32) -> Self {
        self.shutter_count = Some(count);
        self
    }

    /// Sets the mechanical shutter's count, in place of any set before;
    /// [`mechanical_shutter_count`](Self::mechanical_shutter_count) reads
    /// it.
    #[must_use]
    pub fn with_mechanical_shutter_count(mut self, count: u32) -> Self {
        self.mechanical_shutter_count = Some(count);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_empty_state_has_no_value() {
        let state = CameraState::default();
        assert_eq!(state.shutter_count(), None);
        assert_eq!(state.mechanical_shutter_count(), None);
    }

    #[test]
    fn each_with_method_sets_its_own_value_and_replaces_the_last() {
        let state = CameraState::default().with_shutter_count(7);
        assert_eq!(state.shutter_count(), Some(7));
        assert_eq!(state.mechanical_shutter_count(), None);
        let state = state.with_shutter_count(8).with_mechanical_shutter_count(3);
        assert_eq!(state.shutter_count(), Some(8));
        assert_eq!(state.mechanical_shutter_count(), Some(3));
        let state = state.with_mechanical_shutter_count(4);
        assert_eq!(state.shutter_count(), Some(8));
        assert_eq!(state.mechanical_shutter_count(), Some(4));
    }
}
