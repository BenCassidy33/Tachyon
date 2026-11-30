#[inline]
pub fn clamp<T>(value: T, lower: T, upper: T) -> T
where
    T: Ord,
{
    std::cmp::max(lower, std::cmp::min(upper, value))
}

#[inline]
pub fn max<T>(values: impl IntoIterator<Item = T>) -> T
where
    T: Ord,
{
    values
        .into_iter()
        .max()
        .expect("max called with no elements!")
}

#[inline]
pub fn min<T>(values: impl IntoIterator<Item = T>) -> T
where
    T: Ord,
{
    values
        .into_iter()
        .min()
        .expect("min called with no elements!")
}
