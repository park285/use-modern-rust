// since 1.78, edition 2015

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be encoded with `{Format}`",
    label = "unsupported value for `{Format}`",
    note = "implement `Encode` or convert the value first"
)]
pub trait Encode<Format> {
    fn encode(&self);
}
