// SPDX-License-Identifier: MIT OR Apache-2.0

//! The state the camera was in when it took a picture.
//!
//! Besides how it was set, a camera records the state it was in for each
//! picture, such as how many times it had released its shutter, how
//! warm it was, how full its battery, how it was held, which frame of a
//! burst the picture was and how many shots it had taken since it was
//! switched on.
//! [`CameraState`] holds these values, and
//! [`Metadata::camera_state`](crate::Metadata::camera_state) gives them
//! for a file. They are neither the camera's identity, which
//! [`Camera`](crate::Camera) holds, nor a setting the photographer made,
//! which [`CameraSettings`](crate::CameraSettings) holds.

use crate::rational::Rational;

/// The state the camera was in when it took the picture:
///
/// - how many times it had released its shutter, and how many of those
///   releases were its mechanical shutter's;
/// - the temperature around it and its own, on some Sony bodies;
/// - the battery level, on the ILCE-7M2;
/// - how it was held, as its roll, pitch and yaw, on some Nikon bodies;
/// - the picture's place in a burst or bracket, on Sony and recent Nikon
///   bodies;
/// - the shots it had taken since it was switched on, on the ILCE-7M2.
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
    pub(crate) roll: Option<Rational>,
    pub(crate) pitch: Option<Rational>,
    pub(crate) yaw: Option<Rational>,
    pub(crate) sequence_number: Option<u32>,
    pub(crate) shots_since_power_up: Option<u32>,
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
    /// - a Sony file that does not hold 0x9050, such as the DSLRs', or
    ///   whose record is too short;
    /// - the ILCE-6700, 7CM2, 7CR and ZV-E1, whose 0x9050 counts the
    ///   mechanical shutter alone, which
    ///   [`mechanical_shutter_count`](Self::mechanical_shutter_count)
    ///   gives;
    /// - a Sony file whose record's exposure time does not agree with
    ///   Exif's, as in a file whose records a program enciphered twice,
    ///   or whose Exif records no exposure time;
    /// - a Sony count whose three bytes are all `FF`, as on a record mostly
    ///   filled with them;
    /// - a file of another maker's camera, but for the Sony-built
    ///   Hasselblad Lunar's.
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
    /// `None` where the file records no count that raw-files reads:
    ///
    /// - a Nikon body that records only the
    ///   [`shutter_count`](Self::shutter_count), or neither;
    /// - a Sony body other than the four, or a file of theirs that does not
    ///   hold the record, or whose record is too short;
    /// - a Sony file whose record's exposure time does not agree with
    ///   Exif's, or whose Exif records no exposure time;
    /// - a Sony count whose three bytes are all `FF`;
    /// - a file of another maker's camera.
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
    /// - a file that does not hold the record;
    /// - a record that starts with another byte than the body's measured
    ///   files write, as one that a program enciphered twice, or whose
    ///   second byte is another than theirs, 1.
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
    /// Nothing in a file can check this value, so it is read only where
    /// enough files show how it behaves: so far, the ILCE-7M2's.
    ///
    /// `None` where the file records no temperature that raw-files reads:
    ///
    /// - a file of any other body. Some hold a number there that is no
    ///   temperature, such as −125 on the ILCE-7C;
    /// - a file that does not hold the record;
    /// - a record that starts with another byte than the ILCE-7M2's
    ///   measured files write, as one that a program enciphered twice.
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
    /// Nothing in a file can check this value, so it is read only where
    /// enough files show how it behaves: so far, the ILCE-7M2's.
    ///
    /// `None` where the file records no level that raw-files reads:
    ///
    /// - a file of any other body. The newest bodies' record has another
    ///   layout, which holds 0 at this place;
    /// - a file that does not hold the record;
    /// - a record that starts with another byte than the ILCE-7M2's
    ///   measured files write, as one that a program enciphered twice.
    pub fn battery_level(&self) -> Option<u32> {
        self.battery_level
    }

    /// How far the camera was turned about the axis of its lens, in
    /// degrees, on a Nikon file: from 0, held level, up to 360.
    ///
    /// It is the first number of the orientation record in Nikon's
    /// encrypted ShotInfo, decrypted, as stored: a 32-bit number over
    /// 65,536. [`Rational::to_f64`] gives the degrees. It is read on the
    /// D7200, the Z 9 and the Z 30, the bodies whose files single out the
    /// record's place, as the
    /// [NEF notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#7-lensdata-and-shotinfo)
    /// describe.
    ///
    /// Turning the picture counterclockwise by the roll sets it upright.
    /// A camera turned a quarter turn records a roll near 90 where the
    /// picture's [`Orientation`](crate::Orientation) is `Rotate270`, and
    /// near 270 where it is `Rotate90`: the measured files check the
    /// roll at these two turns. A camera held almost level records a
    /// roll near 0 or near 360, so a caller that levels a picture folds
    /// the number first:
    ///
    /// ```
    /// use raw_files::{CameraState, Rational};
    ///
    /// # fn main() -> Result<(), raw_files::ValueError> {
    /// // 358.5 degrees as stored: a turn of 1.5 degrees the other way.
    /// let stored = Rational::new(23_494_656, 65_536)?;
    /// let state = CameraState::default().with_roll(stored);
    /// let degrees = state.roll().map(Rational::to_f64);
    /// let fold = |turn: f64| if turn > 180.0 { turn - 360.0 } else { turn };
    /// assert_eq!(degrees.map(fold), Some(-1.5));
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// The orientation and the roll are recorded apart. A file shot with
    /// the camera's rotation setting off records an upright orientation
    /// whatever its roll.
    ///
    /// `None` where the file records no roll that raw-files reads:
    ///
    /// - a file of another maker's camera;
    /// - a Nikon body other than the three, whose measured files are all
    ///   upright, or record nothing there;
    /// - a file that holds no ShotInfo, or gives no key to decrypt it with;
    /// - a ShotInfo of another version than the body's measured files
    ///   write, or one that holds no orientation record, as some D7200
    ///   JPEGs' does;
    /// - a record whose three numbers are all zero, or whose roll is 360
    ///   degrees or more.
    pub fn roll(&self) -> Option<Rational> {
        self.roll
    }

    /// How far the camera was tilted up or down, in degrees, on a Nikon
    /// file: from 0, held level, up to 360.
    ///
    /// It is the second number of the record that [`roll`](Self::roll)
    /// describes, as stored: a 32-bit number over 65,536. A camera
    /// tilted a little one way records a pitch near 0, and the other way
    /// one near 360, to fold as the roll is. ExifTool's tag
    /// documentation calls it the upward tilt. No measured file checks
    /// which way it runs: only the roll is checked, and the pitch is
    /// read beside it.
    ///
    /// `None` where the file gives no [`roll`](Self::roll), and on the
    /// D7200, which records the roll alone.
    pub fn pitch(&self) -> Option<Rational> {
        self.pitch
    }

    /// The camera's yaw, in degrees, on a Nikon file: from 0 up to 360.
    ///
    /// It is the third number of the record that [`roll`](Self::roll)
    /// describes, as stored: a 32-bit number over 65,536. ExifTool's tag
    /// documentation describes it as the camera's yaw when it is held in
    /// portrait orientation. No measured file checks what it measures:
    /// only the roll is checked, and the yaw is read beside it.
    ///
    /// `None` where the file gives no [`roll`](Self::roll), and on the
    /// D7200, which records the roll alone.
    pub fn yaw(&self) -> Option<Rational> {
        self.yaw
    }

    /// The picture's place in the burst or the bracket it was taken in:
    /// 1 for the first frame, 2 for the second, and so on.
    ///
    /// A burst is the frames taken while the shutter button was held, in
    /// the continuous [`ReleaseMode`](crate::ReleaseMode); a bracket is a
    /// series of frames that differ in one setting, which
    /// [`Bracketing`](crate::Bracketing) names. ExifTool's tag
    /// documentation calls the number SequenceNumber for Sony, Canon,
    /// Fujifilm and Panasonic.
    ///
    /// A Sony file gives its MakerNote's SequenceNumber (0xB04A), as
    /// recorded. 84 of the 108 Sony bodies measured record a number
    /// there. The DSLR-A100 records it as not known, and the other DSLR
    /// bodies, the NEX-3, NEX-5 and NEX-C3, the SLT-A33, SLT-A35 and
    /// SLT-A55V and the DSC-F828 do not record it. It numbers the frames
    /// of a burst and of a bracket, the white balance and DRO brackets
    /// that Sony makes from one exposure included.
    ///
    /// A Nikon file gives the burst's shot number that the MakerNote's
    /// record 0x0056 holds, as recorded. The recent Z bodies write it:
    /// the Z 8, Z 9, Z f, Z5II, Z6III and Z50II among the files measured.
    /// It numbers the frames of a burst.
    ///
    /// The number rises by one from frame to frame, and starts again at
    /// 1 with the next burst. Over 3,161 files of one ILCE-7M2, and 2,544
    /// of one Z 9 shot in bursts of up to 154 frames, it never does
    /// anything else.
    ///
    /// `None` where the file gives no place in a burst:
    ///
    /// - a picture taken alone, for which the camera records 0;
    /// - a file of another maker's camera, a Sony body that records no
    ///   SequenceNumber, such as the NEX-5 and the DSLR bodies, or one
    ///   that records it as not known, or as other than one SHORT;
    /// - a Nikon body that writes no record 0x0056, such as the DSLRs and
    ///   the earlier Z bodies, or a record that is not UNDEFINED, is
    ///   shorter than 12 bytes or holds another version than the one
    ///   measured.
    pub fn sequence_number(&self) -> Option<u32> {
        self.sequence_number
    }

    /// How many shots the camera had taken since it was switched on, this
    /// picture included, on an ILCE-7M2 file: 1 for the first.
    ///
    /// It is the number that Sony's enciphered record 0x9400 holds,
    /// deciphered. Over 3,161 files of one ILCE-7M2 in the order they
    /// were taken it rises by one from shot to shot, and starts again at
    /// 1 when the camera is switched on, never anything else; it reaches
    /// 123. Each frame of a white balance or DRO bracket counts as a
    /// shot, though the camera makes the bracket from one exposure, which
    /// the [`shutter_count`](Self::shutter_count) counts once.
    ///
    /// Nothing in a file can check this value, so it is read only where
    /// enough files show how it behaves: so far, the ILCE-7M2's.
    ///
    /// `None` where the file records no number that raw-files reads:
    ///
    /// - a file of any other body. ExifTool's tag documentation says the
    ///   number is valid only for some bodies, and the ILCE-7M3, 7RM3,
    ///   7SM3 and 9M2 hold numbers from 18,197 to 106,457 there;
    /// - a file that does not hold the record;
    /// - a record that starts with another byte than the ILCE-7M2's
    ///   measured files write, as one that a program enciphered twice;
    /// - a record that holds 0: a count that includes the picture cannot
    ///   be 0, and no measured file holds it.
    pub fn shots_since_power_up(&self) -> Option<u32> {
        self.shots_since_power_up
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

    /// Sets the camera's roll, in degrees, in place of any set before;
    /// [`roll`](Self::roll) reads it. The fraction is kept as given.
    #[must_use]
    pub fn with_roll(mut self, degrees: Rational) -> Self {
        self.roll = Some(degrees);
        self
    }

    /// Sets the camera's pitch, in degrees, in place of any set before;
    /// [`pitch`](Self::pitch) reads it. The fraction is kept as given.
    #[must_use]
    pub fn with_pitch(mut self, degrees: Rational) -> Self {
        self.pitch = Some(degrees);
        self
    }

    /// Sets the camera's yaw, in degrees, in place of any set before;
    /// [`yaw`](Self::yaw) reads it. The fraction is kept as given.
    #[must_use]
    pub fn with_yaw(mut self, degrees: Rational) -> Self {
        self.yaw = Some(degrees);
        self
    }

    /// Sets the picture's place in its burst or bracket, in place of any
    /// set before; [`sequence_number`](Self::sequence_number) reads it.
    /// The number is kept as given, 0 too.
    #[must_use]
    pub fn with_sequence_number(mut self, number: u32) -> Self {
        self.sequence_number = Some(number);
        self
    }

    /// Sets the shots taken since the camera was switched on, in place of
    /// any set before;
    /// [`shots_since_power_up`](Self::shots_since_power_up) reads it.
    /// The number is kept as given, 0 too.
    #[must_use]
    pub fn with_shots_since_power_up(mut self, count: u32) -> Self {
        self.shots_since_power_up = Some(count);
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
        assert_eq!(state.roll(), None);
        assert_eq!(state.pitch(), None);
        assert_eq!(state.yaw(), None);
        assert_eq!(state.sequence_number(), None);
        assert_eq!(state.shots_since_power_up(), None);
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

    #[test]
    fn each_angle_is_set_alone_and_kept_as_given() {
        let degrees = |numerator| Rational {
            numerator,
            denominator: 65_536,
        };
        let empty = CameraState::default();
        assert_eq!(
            empty.clone().with_roll(degrees(1)),
            CameraState {
                roll: Some(degrees(1)),
                ..empty.clone()
            }
        );
        assert_eq!(
            empty.clone().with_pitch(degrees(2)),
            CameraState {
                pitch: Some(degrees(2)),
                ..empty.clone()
            }
        );
        assert_eq!(
            empty.clone().with_yaw(degrees(3)),
            CameraState {
                yaw: Some(degrees(3)),
                ..empty.clone()
            }
        );
        // Not reduced, and no range asked of it: 720/2 stays 720/2.
        let half_turns = Rational {
            numerator: 720,
            denominator: 2,
        };
        let state = empty
            .with_roll(degrees(1))
            .with_pitch(degrees(2))
            .with_yaw(degrees(3))
            .with_roll(half_turns);
        assert_eq!(state.roll(), Some(half_turns));
        assert_eq!(state.pitch(), Some(degrees(2)));
        assert_eq!(state.yaw(), Some(degrees(3)));
    }

    #[test]
    fn the_sequence_number_is_set_alone_and_kept_as_given() {
        let empty = CameraState::default();
        assert_eq!(
            empty.clone().with_sequence_number(3),
            CameraState {
                sequence_number: Some(3),
                ..empty.clone()
            }
        );
        let state = empty.with_sequence_number(3).with_sequence_number(0);
        assert_eq!(state.sequence_number(), Some(0));
    }

    #[test]
    fn the_shots_since_power_up_are_set_alone_and_replace_the_last() {
        let empty = CameraState::default();
        assert_eq!(
            empty.clone().with_shots_since_power_up(42),
            CameraState {
                shots_since_power_up: Some(42),
                ..empty.clone()
            }
        );
        let state = empty
            .with_shots_since_power_up(42)
            .with_sequence_number(2)
            .with_shots_since_power_up(43);
        assert_eq!(state.shots_since_power_up(), Some(43));
        assert_eq!(state.sequence_number(), Some(2));
    }
}
