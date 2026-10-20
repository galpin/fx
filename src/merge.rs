use crate::Ctx;
use anyhow::{Result, bail};

pub fn merge(_ctx: &Ctx, number: u64) -> Result<()> {
    bail!("`fx merge {number}` is not implemented yet")
}
