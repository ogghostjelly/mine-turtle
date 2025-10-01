use std::{fmt::Debug, mem::MaybeUninit, ops};

/// Fixed-size circular buffer, because VecDeque uses slow heap allocations!
pub struct RingBuffer<T, const N: usize> {
    buf: [T; N],
    ptr: usize,
}

impl<T: Debug, const N: usize> Debug for RingBuffer<T, N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut iter = self.iter();
        write!(f, "[")?;
        if let Some(value) = iter.next() {
            value.fmt(f)?;
        }
        for value in iter {
            write!(f, ", ")?;
            value.fmt(f)?;
        }
        write!(f, "]")
    }
}

impl<T, const N: usize> RingBuffer<T, N> {
    pub fn new(buf: [T; N]) -> Self {
        Self { buf, ptr: 0 }
    }

    pub const fn len(&self) -> usize {
        N
    }

    /// Populate the buffer with the elements in the iterator,
    /// or return None if the iterator doesn't have enough elements.
    ///
    /// If the function returns None the iterator is consumed.
    pub fn take_from_iter<I: Iterator<Item = T>>(iter: &mut I) -> Option<Self> {
        let mut arr = MaybeUninit::<[T; N]>::uninit();

        for i in 0..N {
            let ptr = unsafe { arr.assume_init_mut() };
            ptr[i] = iter.next()?;
        }

        Some(Self::new(unsafe { arr.assume_init() }))
    }

    pub fn iter(&self) -> RingBufferIter<T, N> {
        RingBufferIter {
            buf: self,
            index: None,
        }
    }

    /// Append an element to the end of the buffer, removing the first one.
    pub fn push_back(&mut self, value: T) {
        self.buf[self.ptr] = value;
        self.ptr += 1;
        if self.ptr >= N {
            self.ptr = 0;
        }
    }
}

impl<T, const N: usize> ops::Index<usize> for RingBuffer<T, N> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        let mut index = self.ptr + index;
        if index >= N {
            index -= N;
            debug_assert!(index < self.ptr, "index ({index}) out of bounds");
        }
        &self.buf[index]
    }
}

pub struct RingBufferIter<'a, T, const N: usize> {
    buf: &'a RingBuffer<T, N>,
    index: Option<usize>,
}

impl<'a, T, const N: usize> Iterator for RingBufferIter<'a, T, N> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        let index = match self.index {
            Some(index) if index == self.buf.ptr => return None,
            Some(index) => index,
            None => self.buf.ptr,
        };

        self.index = Some((index + 1) % N);
        Some(&self.buf.buf[index])
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn ring_buf() {
        let mut buf = RingBuffer::new([1, 2, 3]);
        buf.push_back(4);
        let mut iter = buf.iter();
        assert_eq!(iter.next(), Some(&2));
        assert_eq!(iter.next(), Some(&3));
        assert_eq!(iter.next(), Some(&4));
        assert_eq!(iter.next(), None);
    }
}
