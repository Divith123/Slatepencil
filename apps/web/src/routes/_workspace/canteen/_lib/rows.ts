import type { DietDto, WalletDto } from "@/lib/domain/canteen";

/**
 * A wallet or a diet record belongs to a student, and the student's id is what names it, so the
 * list keeps that as the row's `id`.
 */
export type WalletRow = WalletDto & { id: string };
export type DietRow = DietDto & { id: string };

export const walletRow = (wallet: WalletDto): WalletRow => ({ ...wallet, id: wallet.studentId });
export const dietRow = (diet: DietDto): DietRow => ({ ...diet, id: diet.studentId });
