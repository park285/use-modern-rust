use std::slice::GetDisjointMutError;

pub fn add_to_pair(
    values: &mut [u32],
    left: usize,
    right: usize,
    delta: u32,
) -> Result<(), GetDisjointMutError> {
    let [a, b] = values.get_disjoint_mut([left, right])?;
    *a += delta;
    *b += delta;
    Ok(())
}
