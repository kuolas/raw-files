// SPDX-License-Identifier: MIT OR Apache-2.0

//! The state the camera was in when it took a picture.
//!
//! Besides how it was set, a camera records the state it was in for each
//! picture, such as how many times it had released its shutter, how
//! warm it was and how full its battery.
//! [`CameraState`] holds these values, and
//! [`Metadata::camera_state`](crate::Metadata::camera_state) gives them
//! for a file. They are neither the camera's identity, which
//! [`Camera`](crate::Camera) holds, nor a setting the photographer made,
//! which [`CameraSettings`](crate::CameraSettings) holds.

/// The state the camera was in when it took the picture:
///
/// - how many times it had released its shutter, and how many of those
///   releases were its mechanical shutter's;
/// - the temperature around it and its own, on some Sony bodies;
/// - the battery level, on the ILCE-7M2.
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
    pub(crate) ambient_temperature: Option<i32>,
    pub(crate) camera_temperature: Option<i32>,
    pub(crate) battery_level: Option<u32>,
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
    /// A Sony file gives the count that its enciphered record 0x9050
    /// holds, deciphered. It is read on the 52 bodies whose files check
    /// the record's layout, which the
    /// [ARW notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#what-the-deciphered-blocks-hold)
    /// list, and only where the record's exposure time agrees with Exif's.
    /// Sony counts exposures: the three pictures of a white balance or DRO
    /// bracket, made from one exposure, share one count. ExifTool's tag
    /// documentation says that the count runs modulo 65536 on some bodies.
    /// The count can fall from one picture to the next: it does twice in
    /// 5,135 files of one ILCE-7M2.
    ///
    /// `None` where the file records no count that raw-files reads:
    ///
    /// - a Nikon body that records none, such as the D100;
    /// - a Sony body whose files pass no layout of 0x9050, such as the
    ///   compacts, or whose files have not been measured;
    /// - the ILCE-6700, 7CM2, 7CR and ZV-E1, whose 0x9050 counts the
    ///   mechanical shutter alone, which
    ///   [`mechanical_shutter_count`](Self::mechanical_shutter_count)
    ///   gives;
    /// - a Sony file whose record's exposure time does not agree with
    ///   Exif's, as in a file whose records a program enciphered twice,
    ///   or whose Exif records no exposure time;
    /// - a count whose three bytes are all `FF`, as on a record mostly
    ///   filled with them.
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
    /// A Sony file gives it on the ILCE-6700, 7CM2, 7CR and ZV-E1: their
    /// enciphered record 0x9050 counts the mechanical shutter's releases
    /// alone, as ExifTool's tag documentation says. They give no
    /// [`shutter_count`](Self::shutter_count).
    ///
    /// `None` where the file records no count that raw-files reads: on
    /// every other Sony body, on a Nikon body that records only the
    /// [`shutter_count`](Self::shutter_count), on a Sony record whose
    /// exposure time does not agree with Exif's, and on a count whose
    /// three bytes are all `FF`.
    pub fn mechanical_shutter_count(&self) -> Option<u32> {
        self.mechanical_shutter_count
    }

    /// The temperature around the camera, in degrees Celsius, on a Sony
    /// file.
    ///
    /// It is the whole number of degrees that Sony's enciphered record
    /// 0x9402 holds, deciphered, and it can be below zero. ExifTool's tag
    /// documentation names the value and no unit: the values measured,
    /// from 10 to 40, say degrees Celsius. It is read on the 54 bodies
    /// whose files check the record, which the
    /// [ARW notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#what-the-deciphered-blocks-hold)
    /// list, and only where the record's focus mode agrees with the
    /// focus mode the file records in the clear.
    ///
    /// `None` where the file records no temperature that raw-files reads:
    ///
    /// - a file of another maker's camera;
    /// - a Sony body whose files do not check the record, such as the
    ///   SLT bodies, or whose files have not been measured;
    /// - a record that holds 0, which the camera writes where it has no
    ///   reading. A temperature of 0 degrees cannot be told from it;
    /// - a record whose focus mode does not agree with the file's own,
    ///   or a file that records no focus mode in the clear;
    /// - a record that starts with another byte than the body's measured
    ///   files write, as one that a program enciphered twice.
    pub fn ambient_temperature(&self) -> Option<i32> {
        self.ambient_temperature
    }

    /// The camera's own temperature, in degrees Celsius, on an ILCE-7M2
    /// file.
    ///
    /// It is the whole number of degrees that Sony's enciphered record
    /// 0x9403 holds, deciphered. ExifTool's tag documentation names the
    /// value and no unit: the values measured say degrees Celsius. On
    /// 5,135 files of one ILCE-7M2 it runs from 14 to 42, and never moves
    /// by more than 2 within a minute.
    /// [`ambient_temperature`](Self::ambient_temperature) gives the
    /// temperature around the camera.
    ///
    /// `None` on every other body. Nothing in a file can check this
    /// value, so it is read only where enough files show how it behaves:
    /// so far, the ILCE-7M2's. Some bodies hold a number there that is no
    /// temperature, such as −125 on the ILCE-7C. `None` too for a record
    /// that starts with another byte than the ILCE-7M2's measured files
    /// write.
    pub fn camera_temperature(&self) -> Option<i32> {
        self.camera_temperature
    }

    /// The battery's level, as recorded, on an ILCE-7M2 file.
    ///
    /// It is the number that Sony's enciphered record 0x9406 holds,
    /// deciphered. It behaves as a percentage of a full battery, but is
    /// not held to 100. Over 5,135 files of one ILCE-7M2 it falls from
    /// picture to picture and rises when the battery is changed, never
    /// moves by more than 1 within a minute, and reaches 108. ExifTool's
    /// tag documentation names the value and no unit. The number is
    /// given as stored, not cut at 100. A 0 is given too: the files that
    /// hold it follow, three weeks on, a picture whose level was 19.
    ///
    /// `None` on every other body. Nothing in a file can check this
    /// value, so it is read only where enough files show how it behaves:
    /// so far, the ILCE-7M2's. The newest bodies' record has another
    /// layout, which holds 0 at this place. `None` too for a record that
    /// starts with another byte than the ILCE-7M2's measured files write.
    pub fn battery_level(&self) -> Option<u32> {
        self.battery_level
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

    /// Sets the temperature around the camera, in degrees Celsius, in
    /// place of any set before;
    /// [`ambient_temperature`](Self::ambient_temperature) reads it.
    #[must_use]
    pub fn with_ambient_temperature(mut self, celsius: i32) -> Self {
        self.ambient_temperature = Some(celsius);
        self
    }

    /// Sets the camera's own temperature, in degrees Celsius, in place of
    /// any set before; [`camera_temperature`](Self::camera_temperature)
    /// reads it.
    #[must_use]
    pub fn with_camera_temperature(mut self, celsius: i32) -> Self {
        self.camera_temperature = Some(celsius);
        self
    }

    /// Sets the battery's level, in place of any set before;
    /// [`battery_level`](Self::battery_level) reads it. The number is
    /// kept as given, above 100 too.
    #[must_use]
    pub fn with_battery_level(mut self, level: u32) -> Self {
        self.battery_level = Some(level);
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
        assert_eq!(state.ambient_temperature(), None);
        assert_eq!(state.camera_temperature(), None);
        assert_eq!(state.battery_level(), None);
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

    #[test]
    fn each_temperature_is_set_alone_and_may_be_below_zero() {
        let empty = CameraState::default();
        assert_eq!(
            empty.clone().with_ambient_temperature(-5),
            CameraState {
                ambient_temperature: Some(-5),
                ..empty.clone()
            }
        );
        assert_eq!(
            empty.clone().with_camera_temperature(31),
            CameraState {
                camera_temperature: Some(31),
                ..empty.clone()
            }
        );
        let state = empty
            .with_ambient_temperature(-5)
            .with_camera_temperature(31)
            .with_ambient_temperature(22);
        assert_eq!(state.ambient_temperature(), Some(22));
        assert_eq!(state.camera_temperature(), Some(31));
    }

    #[test]
    fn the_battery_level_is_set_alone_and_kept_above_100() {
        let empty = CameraState::default();
        assert_eq!(
            empty.clone().with_battery_level(108),
            CameraState {
                battery_level: Some(108),
                ..empty.clone()
            }
        );
        let state = empty.with_battery_level(108).with_battery_level(0);
        assert_eq!(state.battery_level(), Some(0));
    }
}
