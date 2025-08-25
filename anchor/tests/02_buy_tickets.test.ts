import BN from "bn.js";
import { expect, beforeAll } from "vitest";
import { createSolanaClient, KeyPairSigner, getProgramDerivedAddress, getAddressEncoder } from "gill";
import { loadKeypairSignerFromFile } from "gill/node";

import { fetchTokenLotteryConfig, getBuyTicketInstructionAsync, getLotteryappProgramId } from "../src";
import { sendAndConfirm } from "./utils";

const programAddress = getLotteryappProgramId("solana:localnet");
const { rpc } = createSolanaClient({ urlOrMoniker: process.env.ANCHOR_PROVIDER_URL! });

const lotteryId = new BN(1);

describe("Lottery App", () => {
  let payer: KeyPairSigner;

  beforeAll(async () => {
    payer = await loadKeypairSignerFromFile(process.env.ANCHOR_WALLET!);
  });

  it("Should initialize the lottery config", async () => {
    const addressEncoder = getAddressEncoder();
    const payerBalanceBefore = await rpc.getBalance(payer.address).send();

    const [lotteryConfigPda] = await getProgramDerivedAddress({
      programAddress,
      seeds: [Buffer.from("lottery"), lotteryId.toArrayLike(Buffer, "le", 8), addressEncoder.encode(payer.address)],
    });

    const lotterPdaDetailsBefore = await fetchTokenLotteryConfig(rpc, lotteryConfigPda);

    const [lotteryCollectionPda] = await getProgramDerivedAddress({
      programAddress,
      seeds: [Buffer.from("lottery_collection"), lotteryId.toArrayLike(Buffer, "le", 8), addressEncoder.encode(payer.address)],
    });

    const [ticket] = await getProgramDerivedAddress({
      programAddress,
      seeds: [
        Buffer.from("ticket"),
        new BN(lotterPdaDetailsBefore.data.totalTickets).toArrayLike(Buffer, "le", 8),
        addressEncoder.encode(lotteryCollectionPda),
      ],
    });

    const ix = await getBuyTicketInstructionAsync({
      lotteryConfig: lotteryConfigPda,
      lotteryCollection: lotteryCollectionPda,
      signer: payer,
      ticket,
    });

    const sx = await sendAndConfirm({ ix, payer });
    expect(sx).toBeDefined();

    const payerBalanceAfter = await rpc.getBalance(payer.address).send();
    const lotterPdaDetailsAfter = await fetchTokenLotteryConfig(rpc, lotteryConfigPda);

    expect(payerBalanceAfter.value).to.be.toBeLessThan(payerBalanceBefore.value - lotterPdaDetailsBefore.data.ticketPrice);
    expect(lotterPdaDetailsAfter.data.lotteryPotAmount).to.be.equal(
      lotterPdaDetailsBefore.data.lotteryPotAmount + lotterPdaDetailsBefore.data.ticketPrice,
    );
    expect(lotterPdaDetailsAfter.data.totalTickets).to.be.equal(lotterPdaDetailsBefore.data.totalTickets + 1n);
  });
});
