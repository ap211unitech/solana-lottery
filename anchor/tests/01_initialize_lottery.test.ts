import BN from "bn.js";
import { expect, beforeAll } from "vitest";
import { createSolanaClient, KeyPairSigner, LAMPORTS_PER_SOL, getProgramDerivedAddress, getAddressEncoder } from "gill";
import { loadKeypairSignerFromFile } from "gill/node";
import { TOKEN_METADATA_PROGRAM_ADDRESS } from "gill/programs";

import { fetchTokenLotteryConfig, getInitializeConfigInstruction, getInitializeLotteryInstruction, getLotteryappProgramId } from "../src";
import { sendAndConfirm } from "./utils";

const programAddress = getLotteryappProgramId("solana:localnet");
const { rpc } = createSolanaClient({ urlOrMoniker: process.env.ANCHOR_PROVIDER_URL! });

const lotteryId = new BN(1);
const startTime = new BN(1);
const endTime = new BN(1000000);
const ticketPrice = 5 * LAMPORTS_PER_SOL;

const LOTTERY_COLLECTION = {
  name: "Lottery Collection",
  symbol: "LTC",
  uri: "https://drive.google.com/file/d/1aET3d5o2O1Keax-aur-YXGzWOhoooNws/view",
};

describe("Lottery App", () => {
  let payer: KeyPairSigner;

  beforeAll(async () => {
    payer = await loadKeypairSignerFromFile(process.env.ANCHOR_WALLET!);
  });

  it("Should initialize the lottery config", async () => {
    const addressEncoder = getAddressEncoder();

    const [lotteryConfigPda] = await getProgramDerivedAddress({
      programAddress,
      seeds: [Buffer.from("lottery"), lotteryId.toArrayLike(Buffer, "le", 8), addressEncoder.encode(payer.address)],
    });

    const ix = getInitializeConfigInstruction({
      lotteryId,
      startTime,
      endTime,
      signer: payer,
      ticketPrice,
      lottery: lotteryConfigPda,
    });

    const sx = await sendAndConfirm({ ix, payer });
    expect(sx).toBeDefined();

    const lotterPdaDetails = await fetchTokenLotteryConfig(rpc, lotteryConfigPda);

    expect(lotterPdaDetails.address).to.be.equal(lotteryConfigPda);
    expect(lotterPdaDetails.data.startTime).to.be.equal(BigInt(startTime));
    expect(lotterPdaDetails.data.endTime).to.be.equal(BigInt(endTime));
    expect(lotterPdaDetails.data.ticketPrice).to.be.equal(BigInt(ticketPrice));
    expect(lotterPdaDetails.data.authority).to.be.equal(payer.address);
  });

  it("Should initialize the lottery", async () => {
    const addressEncoder = getAddressEncoder();

    const [lotteryConfigPda] = await getProgramDerivedAddress({
      programAddress,
      seeds: [Buffer.from("lottery"), lotteryId.toArrayLike(Buffer, "le", 8), addressEncoder.encode(payer.address)],
    });

    // Initialize lottery
    const [lotteryCollectionPda] = await getProgramDerivedAddress({
      programAddress,
      seeds: [Buffer.from("lottery_collection"), lotteryId.toArrayLike(Buffer, "le", 8), addressEncoder.encode(payer.address)],
    });

    console.log(lotteryCollectionPda);

    const [lotteryCollectionTokenAccount] = await getProgramDerivedAddress({
      programAddress,
      seeds: [Buffer.from("lottery_collection_token_account"), addressEncoder.encode(payer.address), addressEncoder.encode(lotteryCollectionPda)],
    });

    const [lotteryCollectionMetadataAccount] = await getProgramDerivedAddress({
      programAddress: TOKEN_METADATA_PROGRAM_ADDRESS,
      seeds: [Buffer.from("metadata"), addressEncoder.encode(TOKEN_METADATA_PROGRAM_ADDRESS), addressEncoder.encode(lotteryCollectionPda)],
    });

    const [lotteryCollectionMasterEditionAccount] = await getProgramDerivedAddress({
      programAddress: TOKEN_METADATA_PROGRAM_ADDRESS,
      seeds: [
        Buffer.from("metadata"),
        addressEncoder.encode(TOKEN_METADATA_PROGRAM_ADDRESS),
        addressEncoder.encode(lotteryCollectionPda),
        Buffer.from("edition"),
      ],
    });

    const initLotteryIx = getInitializeLotteryInstruction({
      lotteryCollection: lotteryCollectionPda,
      signer: payer,
      lotteryConfig: lotteryConfigPda,
      lotteryCollectionTokenAccount,
      lotteryCollectionMetadata: lotteryCollectionMetadataAccount,
      lotteryCollectionMasterEdition: lotteryCollectionMasterEditionAccount,
      ...LOTTERY_COLLECTION,
    });

    const sx = await sendAndConfirm({ ix: initLotteryIx, payer });

    expect(sx).toBeDefined();
  });
});
