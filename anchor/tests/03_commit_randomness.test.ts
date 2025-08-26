import * as sb from "@switchboard-xyz/on-demand";
import * as anchor from "@coral-xyz/anchor";
import { beforeAll } from "vitest";
import { KeyPairSigner } from "gill";
import { loadKeypairSignerFromFile } from "gill/node";

import { LotteryApp } from "../target/types/lottery_app";
import LotterAppIdl from "../target/idl/lottery_app.json";
import { Program } from "@coral-xyz/anchor";

describe("Lottery App", () => {
  let payer: KeyPairSigner;
  let switchboardIdl: anchor.Idl | null, switchBoardProgram: anchor.Program<anchor.Idl>;
  const rngKp = anchor.web3.Keypair.generate();
  const provider = anchor.AnchorProvider.env();
  const connection = provider.connection;
  const wallet = provider.wallet as anchor.Wallet;
  anchor.setProvider(provider);

  const program = new anchor.Program(LotterAppIdl) as Program<LotteryApp>;

  beforeAll(async () => {
    payer = await loadKeypairSignerFromFile(process.env.ANCHOR_WALLET!);
    switchboardIdl = await Program.fetchIdl(sb.ON_DEMAND_MAINNET_PID, {
      connection: new anchor.web3.Connection("https://api.mainnet-beta.solana.com"),
    });
    switchBoardProgram = new anchor.Program(switchboardIdl);
  });

  it("Should commit randomness account", async () => {
    const queue = new anchor.web3.PublicKey("A43DyUGA7s8eXPxqEjJY6EBu1KKbNgfxF8h17VAHn13w");

    const queueAccount = new sb.Queue(switchBoardProgram, queue);
    console.log("Queue account", queue.toString());
    try {
      await queueAccount.loadData();
    } catch (err) {
      console.log("Queue account not found");
      process.exit(1);
    }

    const [randomness, ix] = await sb.Randomness.create(switchBoardProgram, rngKp, queue);
    console.log("Created randomness account..");
    console.log("Randomness account", randomness.pubkey.toBase58());
    console.log("rkp account", rngKp.publicKey.toBase58());
    const createRandomnessTx = await sb.asV0Tx({
      connection: connection,
      ixs: [ix],
      payer: wallet.publicKey,
      signers: [wallet.payer, rngKp],
      computeUnitPrice: 75_000,
      computeUnitLimitMultiple: 1.3,
    });

    const blockhashContext = await connection.getLatestBlockhashAndContext();

    const createRandomnessSignature = await connection.sendTransaction(createRandomnessTx);
    await connection.confirmTransaction({
      signature: createRandomnessSignature,
      blockhash: blockhashContext.value.blockhash,
      lastValidBlockHeight: blockhashContext.value.lastValidBlockHeight,
    });
    console.log("Transaction Signature for randomness account creation: ", createRandomnessSignature);

    const sbCommitIx = await randomness.commitIx(queue);

    const commitIx = await program.methods
      .commitRandomnessAccount()
      .accounts({
        randomnessAccount: randomness.pubkey,
      })
      .instruction();

    const commitTx = await sb.asV0Tx({
      connection: switchBoardProgram.provider.connection,
      ixs: [sbCommitIx, commitIx],
      payer: wallet.publicKey,
      signers: [wallet.payer],
      computeUnitPrice: 75_000,
      computeUnitLimitMultiple: 1.3,
    });

    const commitSignature = await connection.sendTransaction(commitTx);
    await connection.confirmTransaction({
      signature: commitSignature,
      blockhash: blockhashContext.value.blockhash,
      lastValidBlockHeight: blockhashContext.value.lastValidBlockHeight,
    });
    console.log("Transaction Signature for commit: ", commitSignature);

    // const sbRevealIx = await randomness.revealIx();
    // const revealIx = await program.methods
    //   .chooseAWinner()
    //   .accounts({
    //     randomnessAccountData: randomness.pubkey,
    //   })
    //   .instruction();

    // const revealTx = await sb.asV0Tx({
    //   connection: switchboardProgram.provider.connection,
    //   ixs: [sbRevealIx, revealIx],
    //   payer: wallet.publicKey,
    //   signers: [wallet.payer],
    //   computeUnitPrice: 75_000,
    //   computeUnitLimitMultiple: 1.3,
    // });

    // const revealSignature = await connection.sendTransaction(revealTx);
    // await connection.confirmTransaction({
    //   signature: commitSignature,
    //   blockhash: blockhashContext.value.blockhash,
    //   lastValidBlockHeight: blockhashContext.value.lastValidBlockHeight,
    // });
    // console.log("  Transaction Signature revealTx", revealSignature);
  });
});
