/*
** EPITECH PROJECT, 2026
** types.ts
** File description:
** API DTO TypeScript types
*/

// Mirrors the DTOs of the Rust `shared` crate (JSON as sent by the API).

export type User = {
  id: string;
  username: string;
  email: string;
  created_at: string;
};

export type Campaign = {
  id: string;
  gm_id: string;
  name: string;
  description: string;
  created_at: string;
  updated_at: string;
};

export type Member = {
  user_id: string;
  username: string;
  role: "gm" | "player";
  joined_at: string;
};

export type Invite = {
  id: string;
  campaign_id: string;
  code: string;
  created_at: string;
  expires_at: string;
};

export type LoginInput = { email: string; password: string; remember: boolean };
export type RegisterInput = { username: string; email: string; password: string };
export type CampaignInput = { name: string; description: string };
