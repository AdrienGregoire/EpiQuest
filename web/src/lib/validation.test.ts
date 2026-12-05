/*
** EPITECH PROJECT, 2026
** validation.test.ts
** File description:
** client-side validation tests
*/

import { describe, expect, it } from "vitest";

import {
  validateCampaignName,
  validateDescription,
  validateEmail,
  validateInviteCode,
  validateNewPassword,
  validatePassword,
  validateUsername,
} from "@/lib/validation";

describe("validation", () => {
  it("checks the email", () => {
    expect(validateEmail("  ")).toBe("Enter your email address.");
    expect(validateEmail("alice")).toBe("Enter a valid email address.");
    expect(validateEmail("alice@example")).toBe("Enter a valid email address.");
    expect(validateEmail(" alice@example.com ")).toBeUndefined();
  });

  it("checks the username (1 to 50 characters)", () => {
    expect(validateUsername(" ")).toBe("Choose a username.");
    expect(validateUsername("a".repeat(51))).toBe("Use at most 50 characters.");
    expect(validateUsername("a".repeat(50))).toBeUndefined();
  });

  it("checks the passwords", () => {
    expect(validatePassword("")).toBe("Enter your password.");
    expect(validatePassword("x")).toBeUndefined();
    expect(validateNewPassword("1234567")).toBe("Use at least 8 characters.");
    expect(validateNewPassword("12345678")).toBeUndefined();
  });

  it("checks the campaign name (1 to 100 characters) and description (up to 2000)", () => {
    expect(validateCampaignName(" ")).toBe("Give your campaign a name.");
    expect(validateCampaignName("a".repeat(101))).toBe("Use at most 100 characters.");
    expect(validateCampaignName("a".repeat(100))).toBeUndefined();
    expect(validateDescription("a".repeat(2001))).toBe("Use at most 2000 characters.");
    expect(validateDescription("")).toBeUndefined();
  });

  it("checks the invite code", () => {
    expect(validateInviteCode("  ")).toBe("Enter an invite code.");
    expect(validateInviteCode("ABCD2345")).toBeUndefined();
  });
});
