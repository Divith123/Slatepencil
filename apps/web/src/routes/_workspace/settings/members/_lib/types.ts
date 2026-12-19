export interface Invitation {
  id: string;
  email: string;
  role: string;
  expiresAt: string;
  expired: boolean;
  sentAt: string;
}
