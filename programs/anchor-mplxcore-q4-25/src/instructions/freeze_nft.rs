use anchor_lang::prelude::*;
use mpl_core::{
    accounts::{BaseAssetV1, BaseCollectionV1}, instructions::UpdatePluginV1CpiBuilder, types::{FreezeDelegate, Plugin, UpdateAuthority}, ID as CORE_PROGRAM_ID
};

use crate::{error::MPLXCoreError, state::{CollectionAuthority, MplCore}};

#[derive(Accounts)]
pub struct FreezeNft<'info> {
    #[account(
        constraint = authority.key() == collection_authority.creator @ MPLXCoreError::NotAuthorized
    )]
    pub authority: Signer<'info>,
    #[account(
        mut,
        constraint = asset.update_authority.eq(&UpdateAuthority::Collection(collection.key())) // Require that this token belongs to the correct collection
    )]
    pub asset: Account<'info, BaseAssetV1>,
    #[account(
        mut,
        seeds = [b"collection", collection_authority.key().as_ref()],
        bump = collection_authority.collection_bump,
    )]
    pub collection: Account<'info, BaseCollectionV1>,
    #[account(
        seeds = [b"collection_authority", collection.key().as_ref()],
        bump = collection_authority.bump,
    )]
    pub collection_authority: Account<'info, CollectionAuthority>,
    pub core_program: Program<'info, MplCore>,
    pub system_program: Program<'info, System>,
}

impl<'info> FreezeNft<'info> {
    pub fn freeze_nft(&mut self) -> Result<()> {
        let signer_seeds: &[&[&[u8]]] = &[&[
            b"collection_authority",
            &self.collection.key().to_bytes(),
            &[self.collection_authority.bump],
        ]];

        UpdatePluginV1CpiBuilder::new(&self.core_program.to_account_info())
            .asset(&self.asset.to_account_info())
            .collection(Some(&self.collection.to_account_info()))
            .payer(&self.authority.to_account_info())
            .authority(Some(&self.collection_authority.to_account_info()))
            .system_program(&self.system_program.to_account_info())
            .plugin(Plugin::FreezeDelegate(FreezeDelegate { frozen: true }))
            .invoke_signed(signer_seeds)?;

        Ok(())
    }
}
