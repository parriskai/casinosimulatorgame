//! `csg::utils`
//! Common file for all utils that arent specific to one particular module

use std::{marker::PhantomData, mem::MaybeUninit, ops::{Index, IndexMut}};
use nalgebra::{
    Matrix4, Vector2, Vector3, Vector4
};

/// Converts a CPU-side matrix type into a byte representation needed for passing to
/// GPU APIs.
/// 
/// This is primarily intended for types whose CPU representation differs from 
/// the layout expected by shaders or GPU buffer APIs. For example nalgebra's [`Matrix4`]
pub trait IntoGpuMatrix {
    /// The raw representation used when storing the value in a GPU buffer.
    /// Likely needs to implement [`bytemuck::Pod`] and [`bytemuck::Zeroable`]
    /// However this trait does not enforce that
    type Raw;

    /// Performs a conversion from this value into its GPU-compatable representation
    fn into_gmat(&self) -> Self::Raw;
}


/// Converts a nalgebra [`Matrix4`] of type T into a column-major 2D array.
/// This implementation requires the matrix element type to be [`Copy`].
impl<T: Copy> IntoGpuMatrix for Matrix4<T> {
    type Raw = [[T; 4]; 4];

    fn into_gmat(&self) -> Self::Raw {
        [
            [self[(0, 0)], self[(1, 0)], self[(2, 0)], self[(3, 0)]],
            [self[(0, 1)], self[(1, 1)], self[(2, 1)], self[(3, 1)]],
            [self[(0, 2)], self[(1, 2)], self[(2, 2)], self[(3, 2)]],
            [self[(0, 3)], self[(1, 3)], self[(2, 3)], self[(3, 3)]]
        ]
    }
}

/// Creates an affine transformation that maps one axis-aligned coordinate
///  range to another. 
/// 
/// The resulting matrix maps `src_min` to `dst_min` and `src_max` to 
/// `dst_max`, with points between them scaled linearly. 
/// 
/// The transformation consists of three operations:
/// 1. Translate the source range so that `src_min` is at the origin. 
/// 2. Scale each axis independently to match the destination range. 
/// 3. Translate the result so that the origin is at `dst_min`.
/// 
/// In mathematical terms, for a point `p`: 
///
/// ```text
/// p' = dst_min + (p - src_min) * (dst_max - dst_min) / (src_max - src_min)
/// ```
/// 
/// # Important Notes
/// This function does not explicitly check for zero-sized source dimensions.
/// A zero component in `src_max - src_min` results in division by zero and 
/// therefore produces an infinite or NaN scale factor.
///
/// # Examples
/// 
/// Mapping a unit cube to the range `[-1, 1]`:
/// 
/// ```
/// # use nalgebra::Vector3;
/// # use your_crate::coordinate_transform;
/// let transform = coordinate_transform(
///     Vector3::new(0.0, 0.0, 0.0),
///     Vector3::new(1.0, 1.0, 1.0),
///     Vector3::new(-1.0, -1.0, -1.0),
///     Vector3::new(1.0, 1.0, 1.0)
/// );
/// ```
/// 
/// [`Matrix4`]: nalgebra::Matrix4
/// [`Copy`]: std::marker::Copy
pub fn coordinate_transform(src_min: Vector3<f32>, src_max: Vector3<f32>, dst_min: Vector3<f32>, dst_max: Vector3<f32>) -> Matrix4<f32> {
    let scale = (dst_max - dst_min).component_div(&(src_max - src_min));

    Matrix4::new_translation(&dst_min)
        * Matrix4::new_nonuniform_scaling(&scale)
        * Matrix4::new_translation(&-src_min)
}


pub trait IntoPair<A, B>{
    fn into_pair(self) -> (A, B);
}

impl<A, B> IntoPair<A, B> for (A, B){
    fn into_pair(self) -> (A, B) {self}
}

impl <A> IntoPair<A, ()> for A{
    fn into_pair(self) -> (A, ()) {(self, ())}
}

pub fn transform_point(
    matrix: &[[f32; 4]; 4],
    point: Vector3<f32>,
) -> Vector3<f32> {
    let x = point.x;
    let y = point.y;
    let z = point.z;

    let tx =
        matrix[0][0] * x +
        matrix[1][0] * y +
        matrix[2][0] * z +
        matrix[3][0];

    let ty =
        matrix[0][1] * x +
        matrix[1][1] * y +
        matrix[2][1] * z +
        matrix[3][1];

    let tz =
        matrix[0][2] * x +
        matrix[1][2] * y +
        matrix[2][2] * z +
        matrix[3][2];

    let w =
        matrix[0][3] * x +
        matrix[1][3] * y +
        matrix[2][3] * z +
        matrix[3][3];

    Vector3::new(
        tx / w,
        ty / w,
        tz / w,
    )
}

pub fn vec2_to_vec3<T: nalgebra::Scalar + Copy>(v: Vector2<T>, s: T) -> Vector3<T>{
    Vector3::new(v.x, v.y, s)
}
pub fn vec3_to_vec4<T: nalgebra::Scalar + Copy>(v: Vector3<T>, s: T) -> Vector4<T>{
    Vector4::new(v.x, v.y, v.z, s)
}

pub struct UnorderedVec<const CAP: usize, T: Unpin>{
    buffer: [MaybeUninit<T>; CAP],
    len: usize
} impl<const CAP: usize, T: Unpin> UnorderedVec<CAP, T>{
    pub fn new() -> UnorderedVec<CAP, T>{
        UnorderedVec{
            buffer: [const {MaybeUninit::uninit()}; CAP],
            len: 0
        }
    }

    pub fn len(&self) -> usize{self.len}

    pub fn is_empty(&self) -> bool {self.len == 0}

    pub fn is_full(&self) -> bool {self.len == CAP}

    pub unsafe fn unchecked_push(&mut self, t: T){
        *unsafe {self.buffer.get_unchecked_mut(self.len)} = MaybeUninit::new(t);

        self.len += 1;
    }

    pub fn push(&mut self, t: T){
        debug_assert!(!self.is_full(), "UnorderedVec is full!");

        // Saftey: We just checked
        unsafe {self.unchecked_push(t);}
    }

    pub fn try_push(&mut self, t: T) -> Result<(), T>{
        if self.is_full() {Err(t)}
        else {
            unsafe {self.unchecked_push(t);}
            Ok(())
        }
    }

    pub unsafe fn unchecked_pop(&mut self) -> T{
        self.len -= 1;

        // Saftey: Our upheld invariant is for all indices of self.buffer < self.len the contained value has been init'd
        // This value was (up until the above decrement) < self.len, aliasing axioms hold this is still true
        // Also we enforce T: Unpin so its fineeeee and definitly not a potental UAF surface...
        unsafe {self.buffer.get_unchecked(self.len).assume_init_read()}
    }

    pub fn pop(&mut self) -> T{
        debug_assert!(!self.is_empty(), "UnorderedVec is empty!");

        unsafe {self.unchecked_pop()}
    }

    pub fn try_pop(&mut self) -> Result<T, ()>{
        if self.is_empty() {Err(())}
        else {Ok(unsafe {self.unchecked_pop()})}
    }

    pub unsafe fn unchecked_remove(&mut self, index: usize) -> T {
        self.len -= 1;

        // See UnorderedVec::unchecked_pop() for saftey details
        let value = unsafe{self.buffer.get_unchecked(index).assume_init_read()};

        // Isnt tail so move tail to index
        if index != self.len {
            unsafe{
                std::ptr::copy_nonoverlapping(
                    self.buffer.get_unchecked(self.len),
                    self.buffer.get_unchecked_mut(index),
                    1
                );
            }
        }

        return value
    }

    pub fn remove(&mut self, index: usize) -> T {
        debug_assert!(index < self.len, "Index outside bounds!");

        unsafe {self.unchecked_remove(index)}
    }

    pub fn try_remove(&mut self, index: usize) -> Result<T, ()> {
        if index >= self.len{Err(())}
        else {Ok(unsafe {self.unchecked_remove(index)})}
    }

    pub unsafe fn get_unchecked(&self, index: usize) -> &T{
        unsafe {self.buffer.get_unchecked(index).assume_init_ref()}
    }

    pub fn get(&self, index: usize) -> Option<&T>{
        if index >= self.len{None}
        else {Some(unsafe {self.get_unchecked(index)})}
    }

    pub unsafe fn get_unchecked_mut(&mut self, index: usize) -> &mut T{
        unsafe {self.buffer.get_unchecked_mut(index).assume_init_mut()}
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T>{
        if index >= self.len{None}
        else {Some(unsafe {self.get_unchecked_mut(index)})}
    }

    pub fn retain<F>(&mut self, mut predicate: F) where F: FnMut(&mut T) -> bool{
        let mut index = 0;

        while index < self.len {
            let should_keep = predicate(
                unsafe {
                    self.buffer[index].assume_init_mut()
                }
            );

            // If we plan on keeping it move on
            if should_keep {
                index += 1;
            } else {
                // Otherwise remove the element
                self.len -= 1;
                unsafe {
                    self.buffer[index].assume_init_drop();
                    
                    // And write over it with the tail
                    if index != self.len {
                        std::ptr::copy_nonoverlapping(
                            &self.buffer[self.len],
                            &mut self.buffer[index],
                            1,
                        );
                    }
                }
                // Dont advance, if we weren't at the last index the tail got coppied here and now goes next
            }
        }
    }
} impl<const CAP: usize, T: Unpin> Drop for UnorderedVec<CAP, T>{
    fn drop(&mut self) {
        if self.is_empty(){return;}

        for item in &mut self.buffer[0..self.len]{
            unsafe {item.assume_init_drop();}
        }
    }
} impl<const CAP: usize, T: Unpin> Index<usize> for UnorderedVec<CAP, T>{
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        debug_assert!(index < self.len, "Index out of bounds!");

        unsafe {self.get_unchecked(index)}
    }
} impl<const CAP:usize, T: Unpin> IndexMut<usize> for UnorderedVec<CAP, T>{
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        debug_assert!(index < self.len, "Index out of bounds!");

        unsafe {self.get_unchecked_mut(index)}
    }
} impl<const CAP: usize, T: Unpin> IntoIterator for UnorderedVec<CAP, T>{
    type IntoIter = IntoIter<CAP, T>;
    type Item = T;

    fn into_iter(self) -> Self::IntoIter {
        let this = std::mem::ManuallyDrop::new(self);

        unsafe {
            IntoIter {
                buffer: std::ptr::read(&this.buffer),
                index: 0,
                len: this.len,
            }
        }
    }
}

impl<'inner, const CAP: usize, T: Unpin> IntoIterator for &'inner UnorderedVec<CAP, T>{
    type IntoIter = Iter<'inner, CAP, T>;
    type Item = &'inner T;

    fn into_iter(self) -> Self::IntoIter {
        Iter{
            index: 0,
            inner: self
        }
    }
} impl<'inner, const CAP: usize, T: Unpin> IntoIterator for &'inner mut UnorderedVec<CAP, T>{
    type IntoIter = IterMut<'inner, CAP, T>;
    type Item = &'inner mut T;

    fn into_iter(self) -> Self::IntoIter {
        IterMut {
            ptr: self.buffer.as_mut_ptr().cast(),
            remaining: self.len,
            _marker: PhantomData,
        }
    }
}

pub struct Iter<'inner, const CAP: usize, T: Unpin>{
    index: usize,
    inner: &'inner UnorderedVec<CAP, T>
} impl<'inner, const CAP: usize, T: Unpin> Iterator for Iter<'inner, CAP, T>{
    type Item = &'inner T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.inner.len{
            let value = unsafe {self.inner.get_unchecked(self.index)};
            self.index += 1;
            Some(value)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len();
        (len, Some(len))
    }
} impl<'inner, const CAP: usize, T: Unpin> ExactSizeIterator for Iter<'inner, CAP, T>{
    fn len(&self) -> usize {
        self.inner.len - self.index
    }
}

pub struct IterMut<'inner, const CAP: usize, T: Unpin>{
    ptr: *mut T,
    remaining: usize,
    _marker: PhantomData<&'inner mut T>,
} impl<'inner, const CAP: usize, T: Unpin> Iterator for IterMut<'inner, CAP, T>{
    type Item = &'inner mut T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }

        unsafe {
            let value = &mut *self.ptr;
            self.ptr = self.ptr.add(1);
            self.remaining -= 1;
            Some(value)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len();
        (len, Some(len))
    }
} impl<'inner, const CAP: usize, T: Unpin> ExactSizeIterator for IterMut<'inner, CAP, T>{
    fn len(&self) -> usize {
        self.remaining
    }
}

pub struct IntoIter<const CAP: usize, T> {
    buffer: [MaybeUninit<T>; CAP],
    index: usize,
    len: usize,
} impl<const CAP: usize, T> Iterator for IntoIter<CAP, T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.len {
            return None;
        }

        let value = unsafe {
            self.buffer[self.index].assume_init_read()
        };

        self.index += 1;
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.len - self.index;
        (remaining, Some(remaining))
    }
} impl<const CAP: usize, T> Drop for IntoIter<CAP, T> {
    fn drop(&mut self) {
        for i in self.index..self.len {
            unsafe {
                self.buffer[i].assume_init_drop();
            }
        }
    }
} impl<const CAP: usize, T> ExactSizeIterator for IntoIter<CAP, T> {}