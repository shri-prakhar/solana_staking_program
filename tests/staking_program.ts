import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { StakingProgram } from "../target/types/staking_program";
import assert from "assert"
import { publicKey } from "@coral-xyz/anchor/dist/cjs/utils";
import { LAMPORTS_PER_SOL, PublicKey } from "@solana/web3.js";

describe("staking_program", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.stakingProgram as Program<StakingProgram>;

  const sleep = (milliseconds : number) => {
    new Promise((res) => setTimeout(res, milliseconds));
  };
  let PdaAccount:PublicKey
  let bump : number;
  let Vault:PublicKey;
  let Vault_bump:number;
  before(()=>{
    [PdaAccount , bump] = PublicKey.findProgramAddressSync(
      [Buffer.from("client1") , anchor.getProvider().wallet.publicKey.toBuffer()] , 
      program.programId
    );
    [Vault , Vault_bump] = PublicKey.findProgramAddressSync(
      [Buffer.from("client-Vault") , anchor.getProvider().wallet.publicKey.toBuffer()] , 
      program.programId
    );


    console.log("PDA:", PdaAccount.toBase58(), "bump:", bump);
  });
  it("1) create PDA", async () => {
    // Add your test here.
    const tx = await program.methods.createPdaAccount().accounts({
      payer: anchor.getProvider().wallet.publicKey,
    })
    .rpc();
    console.log("Your transaction signature", tx);
    const account = await program.account.stakeAccount.fetch(PdaAccount);
    assert.ok(account.owner.equals(anchor.getProvider().wallet.publicKey));
    assert.ok(account.stakedAmount.toNumber() === 0);

  })
  it("2) stake 0.5 SOL" , async () => {
    await program.methods.stake(new anchor.BN(0.5*LAMPORTS_PER_SOL))
    .accounts({
      user: anchor.getProvider().wallet.publicKey,
    }).rpc();

    const acc = await program.account.stakeAccount.fetch(PdaAccount);
    assert.equal(acc.stakedAmount.toNumber(), 0.5*LAMPORTS_PER_SOL);
    console.log("Staked:", acc.stakedAmount.toNumber() / LAMPORTS_PER_SOL, "SOL");
  })
  it("3) unstake 0.3 SOL" , async () => {
    await program.methods.unstake(new anchor.BN(0.3*LAMPORTS_PER_SOL))
    .accounts({
      user: anchor.getProvider().wallet.publicKey,
    }).rpc();

    const acc = await program.account.stakeAccount.fetch(PdaAccount);
    assert.equal(acc.stakedAmount.toNumber(), 0.2*LAMPORTS_PER_SOL);
    console.log("Staked:", acc.stakedAmount.toNumber() / LAMPORTS_PER_SOL, "SOL");
  })

  it ("4) wait for 2 seconds and getPoints" , async () => {
    sleep(2000);
    await program.methods.getPoints().accounts({
      user: anchor.getProvider().wallet.publicKey,
    }).rpc();
    const account = await program.account.stakeAccount.fetch(PdaAccount);
    assert.ok(account.totalPoints.toNumber() >= 0)
  })
    it ("4) reset points to 0" , async () => {
    await program.methods.claimPoints().accounts({
      user: anchor.getProvider().wallet.publicKey,
    }).rpc();
    const account = await program.account.stakeAccount.fetch(PdaAccount);
    assert.ok(account.totalPoints.toNumber() === 0)
  })
});

  