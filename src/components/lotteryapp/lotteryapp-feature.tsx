import { useWalletUi } from "@wallet-ui/react";

import { AppHero } from "../app-hero";
import { WalletButton } from "../solana/solana-provider";
import { LotteryappCreate, LotteryappProgram, LotteryappProgramExplorerLink } from "./lotteryapp-ui";

export default function LotteryappFeature() {
  const { account } = useWalletUi();

  if (!account) {
    return (
      <div className="mx-auto max-w-4xl">
        <div className="hero py-[64px]">
          <div className="hero-content text-center">
            <WalletButton />
          </div>
        </div>
      </div>
    );
  }

  return (
    <div>
      <AppHero title="Lotteryapp" subtitle={'Run the program by clicking the "Run program" button.'}>
        <p className="mb-6">
          <LotteryappProgramExplorerLink />
        </p>
        <LotteryappCreate />
      </AppHero>
      <LotteryappProgram />
    </div>
  );
}
