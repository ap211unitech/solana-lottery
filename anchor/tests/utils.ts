import { Blockhash, createSolanaClient, createTransaction, Instruction, KeyPairSigner, signTransactionMessageWithSigners } from "gill";

const { rpc, sendAndConfirmTransaction } = createSolanaClient({ urlOrMoniker: process.env.ANCHOR_PROVIDER_URL! });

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

export const sendAndConfirm = async ({ ix, payer }: { ix: Instruction; payer: KeyPairSigner }) => {
  const tx = createTransaction({
    feePayer: payer,
    instructions: [ix],
    version: "legacy",
    latestBlockhash: await getLatestBlockhash(),
    computeUnitLimit: 400_000,
  });
  const signedTransaction = await signTransactionMessageWithSigners(tx);
  return await sendAndConfirmTransaction(signedTransaction, { commitment: "confirmed" });
};
