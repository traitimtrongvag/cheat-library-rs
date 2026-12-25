#![allow(dead_code)]
use crate::includes::il2cpp_sdk::quaternion;
use crate::includes::il2cpp_sdk::quaternion::Quaternion;
use crate::includes::il2cpp_sdk::vector3::Vector3;
use std::ffi::c_void;

#[repr(C)]
pub struct MonoString {
    pub klass: *mut c_void,
    pub monitor: *mut c_void,
    pub length: i32,
    pub chars: [u16; 0], // Flexible array member
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MonoStringError {
    NegativeLength(i32),
    CapacityExceeded { required: usize, capacity: usize },
    LengthOverflow,
}

impl std::fmt::Display for MonoStringError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NegativeLength(length) => write!(formatter, "invalid MonoString length {length}"),
            Self::CapacityExceeded { required, capacity } => write!(
                formatter,
                "MonoString needs {required} UTF-16 units but capacity is {capacity}"
            ),
            Self::LengthOverflow => formatter.write_str("MonoString length exceeds supported size"),
        }
    }
}

impl std::error::Error for MonoStringError {}

fn validate_mono_string_length(length: usize) -> Result<(), MonoStringError> {
    if length > (isize::MAX as usize) / std::mem::size_of::<u16>() {
        return Err(MonoStringError::LengthOverflow);
    }
    Ok(())
}

impl MonoString {
    /// Reads the string after the caller verifies the flexible-tail allocation.
    ///
    /// # Safety
    ///
    /// `capacity` must not exceed the number of initialized `u16` elements
    /// allocated after this header, and this `MonoString` must remain valid for
    /// the duration of the read. The runtime object does not store its
    /// allocation capacity, so it cannot be checked here.
    pub unsafe fn get_string_with_capacity(
        &self,
        capacity: usize,
    ) -> Result<String, MonoStringError> {
        if self.length < 0 {
            return Err(MonoStringError::NegativeLength(self.length));
        }
        let length = usize::try_from(self.length).map_err(|_| MonoStringError::LengthOverflow)?;
        if length > capacity {
            return Err(MonoStringError::CapacityExceeded {
                required: length,
                capacity,
            });
        }
        validate_mono_string_length(length)?;
        if length == 0 {
            return Ok(String::new());
        }
        let slice = std::slice::from_raw_parts(self.chars.as_ptr(), length);
        Ok(String::from_utf16_lossy(slice))
    }

    /// Replaces the string after the caller verifies the writable tail size.
    ///
    /// # Safety
    ///
    /// `capacity` must not exceed the number of writable `u16` elements
    /// allocated after this header. The caller must have exclusive access to
    /// the entire allocation and ensure that no runtime reader is using it.
    /// The runtime object does not store its allocation capacity, so it cannot
    /// be checked here.
    pub unsafe fn set_with_capacity(
        &mut self,
        s: &str,
        capacity: usize,
    ) -> Result<(), MonoStringError> {
        let utf16: Vec<u16> = s.encode_utf16().collect();
        let length = i32::try_from(utf16.len()).map_err(|_| MonoStringError::LengthOverflow)?;
        if utf16.len() > capacity {
            return Err(MonoStringError::CapacityExceeded {
                required: utf16.len(),
                capacity,
            });
        }
        validate_mono_string_length(utf16.len())?;

        if !utf16.is_empty() {
            let chars_ptr = self.chars.as_mut_ptr();
            std::ptr::copy_nonoverlapping(utf16.as_ptr(), chars_ptr, utf16.len());
        }
        self.length = length;
        Ok(())
    }

    pub fn get_chars(&self) -> *const u16 {
        self.chars.as_ptr()
    }

    pub fn get_length(&self) -> i32 {
        self.length
    }
}

#[repr(C)]
pub struct MonoArray<T> {
    pub klass: *mut c_void,
    pub monitor: *mut c_void,
    pub bounds: *mut c_void,
    pub max_length: i32,
    pub vector: [T; 0], // Flexible array member
}

impl<T> MonoArray<T> {
    pub fn get_length(&self) -> i32 {
        self.max_length
    }

    pub fn try_get_length(&self) -> Option<usize> {
        usize::try_from(self.max_length).ok()
    }

    pub fn get_pointer(&self) -> *const T {
        self.vector.as_ptr()
    }

    pub fn get_pointer_mut(&mut self) -> *mut T {
        self.vector.as_mut_ptr()
    }
}

#[repr(C)]
pub struct MonoList<T> {
    pub unk0: *mut c_void,
    pub unk1: *mut c_void,
    pub items: *mut MonoArray<T>,
    pub size: i32,
    pub version: i32,
}

impl<T> MonoList<T> {
    /// Returns the item buffer from the runtime-owned array.
    ///
    /// # Safety
    ///
    /// `items` must point to a valid `MonoArray<T>` that remains alive while
    /// the returned pointer is used.
    pub unsafe fn get_items(&self) -> *const T {
        if self.items.is_null() {
            std::ptr::null()
        } else {
            (*self.items).get_pointer()
        }
    }

    pub fn get_size(&self) -> i32 {
        self.size
    }

    pub fn get_version(&self) -> i32 {
        self.version
    }
}

#[repr(C)]
pub struct MonoDictionary<K, V> {
    pub unk0: *mut c_void,
    pub unk1: *mut c_void,
    pub keys: *mut MonoArray<K>,
    pub values: *mut MonoArray<V>,
    pub size: i32,
}

impl<K, V> MonoDictionary<K, V> {
    /// Returns the key buffer from the runtime-owned array.
    ///
    /// # Safety
    ///
    /// `keys` must point to a valid `MonoArray<K>` that remains alive while
    /// the returned pointer is used.
    pub unsafe fn get_keys(&self) -> *const K {
        if self.keys.is_null() {
            std::ptr::null()
        } else {
            (*self.keys).get_pointer()
        }
    }

    /// Returns the value buffer from the runtime-owned array.
    ///
    /// # Safety
    ///
    /// `values` must point to a valid `MonoArray<V>` that remains alive while
    /// the returned pointer is used.
    pub unsafe fn get_values(&self) -> *const V {
        if self.values.is_null() {
            std::ptr::null()
        } else {
            (*self.values).get_pointer()
        }
    }

    pub fn get_size(&self) -> i32 {
        self.size
    }
}

pub fn normalize_angle(angle: f32) -> f32 {
    if !angle.is_finite() {
        return 0.0;
    }
    angle.rem_euclid(360.0)
}

pub fn normalize_angles(angles: Vector3) -> Vector3 {
    Vector3::new(
        normalize_angle(angles.x),
        normalize_angle(angles.y),
        normalize_angle(angles.z),
    )
}

pub fn to_euler_rad(q: Quaternion) -> Vector3 {
    let sqw = q.w * q.w;
    let sqx = q.x * q.x;
    let sqy = q.y * q.y;
    let sqz = q.z * q.z;
    let unit = sqx + sqy + sqz + sqw;
    let test = q.x * q.w - q.y * q.z;

    let mut v = Vector3::zero();

    if test > 0.4995 * unit {
        v.y = 2.0 * q.y.atan2(q.x);
        v.x = std::f32::consts::FRAC_PI_2;
        v.z = 0.0;
        return normalize_angles(v * quaternion::RAD2DEG);
    }

    if test < -0.4995 * unit {
        v.y = -2.0 * q.y.atan2(q.x);
        v.x = -std::f32::consts::FRAC_PI_2;
        v.z = 0.0;
        return normalize_angles(v * quaternion::RAD2DEG);
    }

    let q_rotated = Quaternion::new(q.w, q.z, q.x, q.y);
    v.y = (2.0 * q_rotated.x * q_rotated.w + 2.0 * q_rotated.y * q_rotated.z)
        .atan2(1.0 - 2.0 * (q_rotated.z * q_rotated.z + q_rotated.w * q_rotated.w));
    v.x = (2.0 * (q_rotated.x * q_rotated.z - q_rotated.w * q_rotated.y)).asin();
    v.z = (2.0 * q_rotated.x * q_rotated.y + 2.0 * q_rotated.z * q_rotated.w)
        .atan2(1.0 - 2.0 * (q_rotated.y * q_rotated.y + q_rotated.z * q_rotated.z));

    normalize_angles(v * quaternion::RAD2DEG)
}

pub fn get_rotation_to_location(
    target_location: Vector3,
    y_bias: f32,
    my_loc: Vector3,
) -> Quaternion {
    Quaternion::look_rotation(
        (target_location + Vector3::new(0.0, y_bias, 0.0)) - my_loc,
        Vector3::new(0.0, 1.0, 0.0),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObscuredValueError {
    NullAddress,
    AddressOverflow,
    MisalignedAddress,
}

impl std::fmt::Display for ObscuredValueError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::NullAddress => "obscured value address is null",
            Self::AddressOverflow => "obscured value address overflow",
            Self::MisalignedAddress => "obscured value address is not i32-aligned",
        })
    }
}

impl std::error::Error for ObscuredValueError {}

fn obscured_value_ptr(location: usize, offset: usize) -> Result<*mut i32, ObscuredValueError> {
    if location == 0 {
        return Err(ObscuredValueError::NullAddress);
    }
    let address = location
        .checked_add(offset)
        .ok_or(ObscuredValueError::AddressOverflow)?;
    if address % std::mem::align_of::<i32>() != 0 {
        return Err(ObscuredValueError::MisalignedAddress);
    }
    Ok(address as *mut i32)
}

/// Reads an obscured integer from a caller-owned runtime object.
///
/// # Safety
///
/// `location` must point to a live, readable ObscuredInt-compatible object
/// containing aligned `i32` values at offsets 0 and 4.
pub unsafe fn get_obscured_int_value(location: usize) -> Result<i32, ObscuredValueError> {
    let key = std::ptr::read(obscured_value_ptr(location, 0)?);
    let value = std::ptr::read(obscured_value_ptr(location, 4)?);
    Ok(value ^ key)
}

/// Reads an obscured boolean from a caller-owned runtime object.
///
/// # Safety
///
/// `location` must point to a live, readable ObscuredBool-compatible object
/// containing aligned `i32` values at offsets 8 and 12.
pub unsafe fn get_obscured_bool_value(location: usize) -> Result<bool, ObscuredValueError> {
    let key = std::ptr::read(obscured_value_ptr(location, 8)?);
    let value = std::ptr::read(obscured_value_ptr(location, 12)?);
    Ok((value ^ key) != 0)
}

/// Writes an obscured integer to a caller-owned runtime object.
///
/// # Safety
///
/// `location` must point to a live, exclusively writable ObscuredInt-compatible
/// object containing aligned `i32` values at offsets 0 and 4.
pub unsafe fn set_obscured_int_value(
    location: usize,
    value: i32,
) -> Result<(), ObscuredValueError> {
    let key = std::ptr::read(obscured_value_ptr(location, 0)?);
    std::ptr::write(obscured_value_ptr(location, 4)?, value ^ key);
    Ok(())
}

/// Reads an obscured float from a caller-owned runtime object.
///
/// # Safety
///
/// `location` must point to a live, readable ObscuredFloat-compatible object
/// containing aligned `i32` values at offsets 0 and 4.
pub unsafe fn get_obscured_float_value(location: usize) -> Result<f32, ObscuredValueError> {
    let key = std::ptr::read(obscured_value_ptr(location, 0)?);
    let value = std::ptr::read(obscured_value_ptr(location, 4)?);
    Ok(f32::from_bits((value ^ key) as u32))
}

/// Writes an obscured float to a caller-owned runtime object.
///
/// # Safety
///
/// `location` must point to a live, exclusively writable ObscuredFloat-compatible
/// object containing aligned `i32` values at offsets 0 and 4.
pub unsafe fn set_obscured_float_value(
    location: usize,
    value: f32,
) -> Result<(), ObscuredValueError> {
    let key = std::ptr::read(obscured_value_ptr(location, 0)?);
    std::ptr::write(
        obscured_value_ptr(location, 4)?,
        (value.to_bits() as i32) ^ key,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C)]
    struct MonoStringStorage {
        klass: *mut c_void,
        monitor: *mut c_void,
        length: i32,
        chars: [u16; 4],
    }

    #[test]
    fn mono_string_checks_capacity_before_reading_or_writing() {
        let mut storage = MonoStringStorage {
            klass: std::ptr::null_mut(),
            monitor: std::ptr::null_mut(),
            length: 1,
            chars: [b'x' as u16, 0, 0, 0],
        };
        let string = unsafe { &mut *(&mut storage as *mut MonoStringStorage).cast::<MonoString>() };

        assert_eq!(
            unsafe { string.set_with_capacity("five!", 4) },
            Err(MonoStringError::CapacityExceeded {
                required: 5,
                capacity: 4
            })
        );
        assert_eq!(string.length, 1);
        assert_eq!(unsafe { *string.chars.as_ptr() }, b'x' as u16);

        unsafe { string.set_with_capacity("A🦀", 4).unwrap() };
        assert_eq!(
            unsafe { string.get_string_with_capacity(4).unwrap() },
            "A🦀"
        );
        assert_eq!(string.length, 3);
    }

    #[test]
    fn mono_string_rejects_negative_lengths() {
        let storage = MonoStringStorage {
            klass: std::ptr::null_mut(),
            monitor: std::ptr::null_mut(),
            length: -1,
            chars: [0; 4],
        };
        let string = unsafe { &*(&storage as *const MonoStringStorage).cast::<MonoString>() };
        assert_eq!(
            unsafe { string.get_string_with_capacity(4) },
            Err(MonoStringError::NegativeLength(-1))
        );
    }

    #[test]
    fn mono_string_rejects_unrepresentable_slice_lengths() {
        assert_eq!(
            validate_mono_string_length(usize::MAX),
            Err(MonoStringError::LengthOverflow)
        );
    }

    #[test]
    fn obscured_helpers_validate_address_shape_and_round_trip_values() {
        unsafe {
            assert_eq!(
                get_obscured_int_value(0),
                Err(ObscuredValueError::NullAddress)
            );
            assert_eq!(
                get_obscured_int_value(1),
                Err(ObscuredValueError::MisalignedAddress)
            );
        }
        assert_eq!(
            obscured_value_ptr(usize::MAX - 3, 4),
            Err(ObscuredValueError::AddressOverflow)
        );

        let mut int_storage = [0x1234i32, 0];
        let int_address = int_storage.as_mut_ptr() as usize;
        unsafe {
            set_obscured_int_value(int_address, -987).unwrap();
            assert_eq!(get_obscured_int_value(int_address).unwrap(), -987);
        }

        let mut float_storage = [0x5678i32, 0];
        let float_address = float_storage.as_mut_ptr() as usize;
        unsafe {
            set_obscured_float_value(float_address, -12.5).unwrap();
            assert_eq!(get_obscured_float_value(float_address).unwrap(), -12.5);
        }

        let mut bool_storage = [0i32, 0, 0x55, 0x54];
        let bool_address = bool_storage.as_mut_ptr() as usize;
        assert!(unsafe { get_obscured_bool_value(bool_address).unwrap() });
    }
}
