import * as anchor from "@coral-xyz/anchor";
import * as web3 from "@solana/web3.js";
import type { GestorTareas } from "../target/types/gestor_tareas";

// Configure the client to use the local cluster
anchor.setProvider(anchor.AnchorProvider.env());

const program = anchor.workspace.GestorTareas as anchor.Program<GestorTareas>;

// Client
console.log("My address:", program.provider.publicKey.toString());
const balance = await program.provider.connection.getBalance(program.provider.publicKey);
console.log(`My balance: ${balance / web3.LAMPORTS_PER_SOL} SOL`);
