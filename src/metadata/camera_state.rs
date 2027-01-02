// SPDX-License-Identifier: GPL-3.0-or-later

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
/// - the temperature around it, on some Sony bodies, and its own, on Canon bodies and
///   the ILCE-7M2;
/// - the battery level, on the ILCE-7M2;
/// - how it was held, as its roll and pitch, on some Nikon and recent Canon bodies, and
///   its yaw, on some Nikon bodies;
/// - the picture's place in a burst or bracket, on Sony and recent Nikon
///   bodies and some Canon compacts;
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
    /// A Canon CR3 gives the count that its timed metadata has in the record CameraInfo,
    /// on nine bodies: the EOS R5, R6, R6 Mark II, R7, R8, R10, R50 and RP, and the
    /// PowerShot G5 X Mark II. On each, the count rises from picture to picture over
    /// three files or more of one camera. It is read only where the temperature in the
    /// same record agrees with the camera's
    /// [`camera_temperature`](Self::camera_temperature).
    /// ExifTool's tag documentation says that it counts the electronic shutter's
    /// releases too.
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
    /// - a Canon CR2, JPEG, TIFF picture or DNG, or a CR3 of another body than the nine;
    /// - a CR3 that records no temperature or no CameraInfo, or one that ends before
    ///   the count;
    /// - a CR3 whose two temperatures do not agree, as after a firmware update that
    ///   moved them;
    /// - a CR3 that records 0 or 65,535, which ExifTool's tag documentation says
    ///   stand for no count on some of the nine;
    /// - a file of another maker's camera, but for the Sony-built
    ///   Hasselblad Lunar's.
    #[must_use]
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
    #[must_use]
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
    #[must_use]
    pub fn ambient_temperature(&self) -> Option<i32> {
        self.ambient_temperature
    }

    /// The camera's own temperature, in degrees Celsius, on a Canon or an
    /// ILCE-7M2 file.
    /// [`ambient_temperature`](Self::ambient_temperature) gives the
    /// temperature around the camera.
    ///
    /// A Canon file gives number 12 of its MakerNote's ShotInfo, less 128. Every
    /// body measured that writes CR3 files records it, and so do the EOS DSLRs, but for
    /// the oldest. ExifTool's tag documentation names the value, and
    /// ExifTool, run as a reader, gives these degrees. The files measured hold 7 to 53.
    /// On 137 files of one EOS REBEL T5i it moves by more than 2 within a minute
    /// once.
    ///
    /// An ILCE-7M2 file gives the whole number of degrees that Sony's enciphered
    /// record 0x9403 holds, deciphered. ExifTool's tag documentation names the
    /// value and no unit: the values measured say degrees Celsius. On
    /// 5,135 files of one ILCE-7M2 it runs from 14 to 42, and never moves
    /// by more than 2 within a minute.
    /// Nothing in a file can check Sony's value, so it is read only where
    /// enough files show how it behaves: so far, the ILCE-7M2's.
    ///
    /// `None` where the file records no temperature that raw-files reads:
    ///
    /// - a file of another maker's camera, or of another Sony body. Some of
    ///   Sony's hold a number there that is no temperature, such as −125 on
    ///   the ILCE-7C;
    /// - a PowerShot or an EOS M body that writes no CR3 files, such as the PowerShot
    ///   G7 X or the EOS M10. Most have a temperature in another record, which
    ///   raw-files does not read;
    /// - one of the oldest EOS DSLRs, such as the EOS-1D, 20D or 350D;
    /// - a file that does not hold the record;
    /// - a record that starts with another byte than the ILCE-7M2's
    ///   measured files write, as one that a program enciphered twice.
    #[must_use]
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
    #[must_use]
    pub fn battery_level(&self) -> Option<u32> {
        self.battery_level
    }

    /// How far the camera was turned about the axis of its lens, in
    /// degrees, on a Nikon or a Canon file: from 0, held level, up to 360.
    /// [`Rational::to_f64`] gives the degrees.
    ///
    /// Turning the picture counterclockwise by the roll sets it upright.
    /// A camera held almost level records a roll near 0 or near 360, so a
    /// caller that levels a picture folds the number first:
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
    /// A Nikon file gives the first number of the orientation record in
    /// Nikon's encrypted ShotInfo, decrypted, as stored: a 32-bit number over
    /// 65,536. It is read on the
    /// D7200, the Z 9 and the Z 30, the bodies whose files single out the
    /// record's place, as the
    /// [NEF notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#7-lensdata-and-shotinfo)
    /// describe. A camera turned a quarter turn records a roll near 90 where the
    /// picture's [`Orientation`](crate::Orientation) is `Rotate270`, and
    /// near 270 where it is `Rotate90`: the measured files check the
    /// roll at these two turns.
    ///
    /// A Canon file gives number 4 of its MakerNote's LevelInfo, as stored: tenths of a
    /// degree, over 10. The EOS R5 Mark II, R6 Mark III and R50 V write that record, among
    /// the bodies measured. Four pictures of an EOS R6 Mark III check the roll. They
    /// record 356.5 degrees, a turn of 3.5 the other way, and what stands upright in them
    /// leans by that much. No measured file is turned a quarter turn.
    ///
    /// `None` where the file records no roll that raw-files reads:
    ///
    /// - a file of another maker's camera;
    /// - a Canon body that does not write LevelInfo, which most do not;
    /// - a Nikon body other than the three, whose measured files are all
    ///   upright, or record nothing there;
    /// - a Nikon file that holds no ShotInfo, or gives no key to decrypt it with;
    /// - a Nikon ShotInfo of another version than the body's measured files
    ///   write, or one that holds no orientation record, as some D7200
    ///   JPEGs' does;
    /// - a Nikon record whose three numbers are all zero, or whose roll is 360
    ///   degrees or more;
    /// - a Canon record whose roll or pitch is 360 degrees or more.
    #[must_use]
    pub fn roll(&self) -> Option<Rational> {
        self.roll
    }

    /// How far the camera was tilted up or down, in degrees, on a Nikon
    /// or a Canon file: from 0, held level, up to 360.
    ///
    /// A camera tilted a little one way records a pitch near 0, and the other
    /// way one near 360, to fold as the roll is.
    ///
    /// A Nikon file gives the second number of the record that
    /// [`roll`](Self::roll) describes, as stored: a 32-bit number over 65,536.
    /// ExifTool's tag documentation calls it the upward tilt. No measured
    /// Nikon file checks which way it runs: only the roll is checked, and the
    /// pitch is read beside it.
    ///
    /// A Canon file gives number 5 of LevelInfo, as stored, over 10. A camera that looks up
    /// records a pitch near 0, and one that looks down one near 360. Two pictures of an
    /// EOS R5 Mark II check which way it runs: they look down on a table, and record 323
    /// degrees, which is 37 below level.
    ///
    /// `None` where the file gives no [`roll`](Self::roll), and on the
    /// D7200, which records the roll alone.
    #[must_use]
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
    /// `None` where the file gives no [`roll`](Self::roll), on the
    /// D7200, which records the roll alone, and on a Canon file, whose record has no
    /// yaw.
    #[must_use]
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
    /// A Canon file gives number 9 of its MakerNote's ShotInfo, where the camera was
    /// in continuous drive. Compacts write it, such as the PowerShot G7 X. The files
    /// measured hold 1 or 2, and none of them are frames of one burst.
    ///
    /// On Sony's and Nikon's files the number rises by one from frame to frame, and
    /// starts again at 1 with the next burst. Over 3,161 files of one ILCE-7M2, and 2,544
    /// of one Z 9 shot in bursts of up to 154 frames, it never does
    /// anything else.
    ///
    /// `None` where the file gives no place in a burst:
    ///
    /// - a picture taken alone;
    /// - a Canon EOS body, which records 0 in continuous drive too;
    /// - a Canon file whose drive mode is not a continuous one that raw-files
    ///   names. PowerShots have one more, whose code no documentation names, and
    ///   record 1 there for pictures taken alone;
    /// - a file of another maker's camera, a Sony body that records no
    ///   SequenceNumber, such as the NEX-5 and the DSLR bodies, or one
    ///   that records it as not known, or as other than one SHORT;
    /// - a Nikon body that writes no record 0x0056, such as the DSLRs and
    ///   the earlier Z bodies, or a record that is not UNDEFINED, does
    ///   not hold 16 bytes or holds another version than the one
    ///   measured.
    #[must_use]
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
    #[must_use]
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
mod tests;
