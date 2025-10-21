use anchor_lang::prelude::Pubkey;

#[derive(Debug, Clone)]
pub struct MplCore;

impl anchor_lang::Id for MplCore {
    fn id() -> Pubkey {
        mpl_core::programs::MPL_CORE_ID
    }
}