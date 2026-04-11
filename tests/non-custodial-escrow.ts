import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { NonCustodialEscrow } from "../target/types/non_custodial_escrow";
import NodeWallet from "@project-serum/anchor/dist/cjs/nodewallet";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  TOKEN_PROGRAM_ID,
  getAccount
} from "@solana/spl-token";

describe("non-custodial-escrow", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.NonCustodialEscrow as Program<NonCustodialEscrow>;
  const seller = provider.wallet.publicKey;
  const buyer = anchor.web3.Keypair.generate();
  const payer = (provider.wallet as NodeWallet).payer;
  const escrow_x_token = anchor.web3.Keypair.generate();

  let seller_x_tokens = anchor.web3.PublicKey;
  let x_mint = anchor.web3.PublicKey;
  let y_mint = anchor.web3.PublicKey;
  let escrow = anchor.web3.PublicKey;

  before(async () => {
    [escrow] =  anchor.web3.PublicKey.findProgramAddressSync(
      [anchor.utils.bytes.utf8.encode("escrow"), seller.toBuffer()],
      program.programId
    )
  })


  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.initialize().rpc();
    console.log("Your transaction signature", tx);
  });
});
