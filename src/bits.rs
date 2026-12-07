pub trait BitsIterator: Iterator<Item = bool> + DoubleEndedIterator + ExactSizeIterator { }

// Every iterator with the right capabilities is a BitsIterator.
impl<T> BitsIterator for T
where
    T: Iterator<Item = bool> + DoubleEndedIterator + ExactSizeIterator,
{
}