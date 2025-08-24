import BN from "bn.js";
import { expect, beforeAll } from "vitest";
import {
  Blockhash,
  createSolanaClient,
  createTransaction,
  Instruction,
  KeyPairSigner,
  signTransactionMessageWithSigners,
  LAMPORTS_PER_SOL,
  getProgramDerivedAddress,
  getAddressEncoder,
} from "gill";
import { loadKeypairSignerFromFile } from "gill/node";

import { fetchTokenLotteryConfig, getInitializeLotteryInstruction, getLotteryappProgramId } from "../src";

const programAddress = getLotteryappProgramId("solana:localnet");
const { rpc, sendAndConfirmTransaction } = createSolanaClient({ urlOrMoniker: process.env.ANCHOR_PROVIDER_URL! });

const lotteryId = new BN(1);
const startTime = Date.now();
const endTime = Date.now() + 1000000;
const ticketPrice = 5 * LAMPORTS_PER_SOL;

describe("Lottery App", () => {
  let payer: KeyPairSigner;

  beforeAll(async () => {
    payer = await loadKeypairSignerFromFile(process.env.ANCHOR_WALLET!);
  });

  it("Should run the program and initialize the lottery", async () => {
    const addressEncoder = getAddressEncoder();

    const [lottery_pda] = await getProgramDerivedAddress({
      programAddress,
      seeds: [Buffer.from("lottery"), lotteryId.toArrayLike(Buffer, "le", 8), addressEncoder.encode(payer.address)],
    });

    const ix = getInitializeLotteryInstruction({
      lotteryId,
      startTime,
      endTime,
      signer: payer,
      ticketPrice,
      lottery: lottery_pda,
    });

    const sx = await sendAndConfirm({ ix, payer });
    expect(sx).toBeDefined();

    const lotterPdaDetails = await fetchTokenLotteryConfig(rpc, lottery_pda);

    expect(lotterPdaDetails.address).to.be.equal(lottery_pda);
    expect(lotterPdaDetails.data.startTime).to.be.equal(BigInt(startTime));
    expect(lotterPdaDetails.data.endTime).to.be.equal(BigInt(endTime));
    expect(lotterPdaDetails.data.ticketPrice).to.be.equal(BigInt(ticketPrice));
    expect(lotterPdaDetails.data.authority).to.be.equal(payer.address);
  });
});

// Helper function to keep the tests DRY
let latestBlockhash: Awaited<ReturnType<typeof getLatestBlockhash>> | undefined;
async function getLatestBlockhash(): Promise<Readonly<{ blockhash: Blockhash; lastValidBlockHeight: bigint }>> {
  if (latestBlockhash) {
    return latestBlockhash;
  }
  return await rpc
    .getLatestBlockhash()
    .send()
    .then(({ value }) => value);
}

async function sendAndConfirm({ ix, payer }: { ix: Instruction; payer: KeyPairSigner }) {
  const tx = createTransaction({
    feePayer: payer,
    instructions: [ix],
    version: "legacy",
    latestBlockhash: await getLatestBlockhash(),
  });
  const signedTransaction = await signTransactionMessageWithSigners(tx);
  return await sendAndConfirmTransaction(signedTransaction);
}
