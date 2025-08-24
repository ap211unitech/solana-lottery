import BN from "bn.js";
import { expect, beforeAll } from "vitest";
import { createSolanaClient, KeyPairSigner, LAMPORTS_PER_SOL, getProgramDerivedAddress, getAddressEncoder } from "gill";
import { loadKeypairSignerFromFile } from "gill/node";

import { fetchTokenLotteryConfig, getInitializeLotteryInstruction, getLotteryappProgramId } from "../src";
import { sendAndConfirm } from "./utils";

const programAddress = getLotteryappProgramId("solana:localnet");
const { rpc } = createSolanaClient({ urlOrMoniker: process.env.ANCHOR_PROVIDER_URL! });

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
