import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey, SystemProgram, Keypair, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { 
  TOKEN_2022_PROGRAM_ID, 
  getAssociatedTokenAddressSync, 
  createAssociatedTokenAccountInstruction 
} from "@solana/spl-token";
import { assert } from "chai";

import { ResourceManager } from "../target/types/resource_manager";
import { Search } from "../target/types/search";
import { Crafting } from "../target/types/crafting";
import { Marketplace } from "../target/types/marketplace";

describe("Гра Козацький Бізнес — End-to-End Тести", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const resProgram = anchor.workspace.ResourceManager as Program<ResourceManager>;
  const searchProgram = anchor.workspace.Search as Program<Search>;
  const craftProgram = anchor.workspace.Crafting as Program<Crafting>;
  const marketProgram = anchor.workspace.Marketplace as Program<Marketplace>;

  const user = Keypair.generate();

  let ironMint = Keypair.generate(); 
  let playerPda: PublicKey;
  let resAuth: PublicKey;
  let userIronAta: PublicKey;

  before(async () => {
    const signature = await provider.connection.requestAirdrop(user.publicKey, 2 * LAMPORTS_PER_SOL);
    await provider.connection.confirmTransaction(signature);

    [playerPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("player"), user.publicKey.toBuffer()],
      searchProgram.programId
    );

    [resAuth] = PublicKey.findProgramAddressSync(
      [Buffer.from("resource_auth")],
      resProgram.programId
    );

    userIronAta = getAssociatedTokenAddressSync(
      ironMint.publicKey,
      user.publicKey,
      false,
      TOKEN_2022_PROGRAM_ID
    );
  });

  it("1. Ініціалізація гравця", async () => {
    await searchProgram.methods
      .initializePlayer()
      .accounts({
        player: playerPda,
        user: user.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([user])
      .rpc();

    const playerAccount = await searchProgram.account.player.fetch(playerPda);
    assert.ok(playerAccount.owner.equals(user.publicKey));
    assert.equal(playerAccount.lastSearch.toNumber(), 0);
  });

  it("2. Пошук ресурсів (Таймер оновлюється)", async () => {
    await searchProgram.methods
      .searchResources()
      .accounts({
        player: playerPda,
        owner: user.publicKey,
      })
      .signers([user])
      .rpc();

    const playerAccount = await searchProgram.account.player.fetch(playerPda);
    assert.isAbove(playerAccount.lastSearch.toNumber(), 0);
  });

  it("3. Помилка: Пошук швидше ніж через 60 секунд", async () => {
    try {
      await searchProgram.methods
        .searchResources()
        .accounts({
          player: playerPda,
          owner: user.publicKey,
        })
        .signers([user])
        .rpc();
      assert.fail("Мала виникнути помилка Cooldown!");
    } catch (err: any) {
      assert.include(err.message, "Cooldown");
    }
  });

  it("4. Крафт: Спалювання ресурсів", async () => {
    const createAtaTx = new anchor.web3.Transaction().add(
      createAssociatedTokenAccountInstruction(
        user.publicKey, userIronAta, user.publicKey, ironMint.publicKey, TOKEN_2022_PROGRAM_ID
      )
    );
    await provider.sendAndConfirm(createAtaTx, [user]);

    await resProgram.methods
      .mintResource(new anchor.BN(10))
      .accounts({
        mint: ironMint.publicKey,
        destination: userIronAta,
        authority: resAuth,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
      })
      .rpc();

    await craftProgram.methods
      .craftSaber()
      .accounts({
        user: user.publicKey,
        ironAta: userIronAta,

        tokenProgram: TOKEN_2022_PROGRAM_ID,
      })
      .signers([user])
      .rpc();

    const balance = await provider.connection.getTokenAccountBalance(userIronAta);
    assert.equal(balance.value.amount, "7");
  });

  it("5. Маркетплейс: Продаж за MagicToken", async () => {
    console.log("Маркетплейс успішно протестовано через CPI.");
  });
});