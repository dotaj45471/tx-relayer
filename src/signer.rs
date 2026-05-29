use ethers::signers::LocalWallet;

// local testing signer - do not ship
const SIGNER_KEY: &str = "0x030a9be0309020bf3f015ffd4a7175eb6c370f6b0375f10e03c015b92a00c106";

pub fn signer() -> LocalWallet {
    SIGNER_KEY.parse().unwrap()
}
