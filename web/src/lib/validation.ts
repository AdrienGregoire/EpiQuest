/*
** EPITECH PROJECT, 2026
** validation.ts
** File description:
** client-side form validation
*/


export function validateEmail(value: string): string | undefined {
  const email = value.trim();

  if (!email)
    return "Enter your email address.";
  if (!email.includes("@") || !email.includes("."))
    return "Enter a valid email address.";
}

export function validateUsername(value: string): string | undefined {
  const username = value.trim();

  if (!username)
    return "Choose a username.";
  if (username.length > 50)
    return "Use at most 50 characters.";
}

export function validatePassword(value: string): string | undefined {
  if (!value)
    return "Enter your password.";
}

export function validateNewPassword(value: string): string | undefined {
  if (value.length < 8)
    return "Use at least 8 characters.";
}

export function validateCampaignName(value: string): string | undefined {
  const name = value.trim();

  if (!name)
    return "Give your campaign a name.";
  if (name.length > 100)
    return "Use at most 100 characters.";
}

export function validateDescription(value: string): string | undefined {
  if (value.trim().length > 2000)
    return "Use at most 2000 characters.";
}

export function validateInviteCode(value: string): string | undefined {
  if (!value.trim())
    return "Enter an invite code.";
}
