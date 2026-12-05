/*
** EPITECH PROJECT, 2026
** login.tsx
** File description:
** login page
*/

import { useState, type FormEvent } from "react";
import { Link } from "react-router";
import { useLogin } from "@/api/auth";
import { GoogleButton } from "@/components/auth/google-button";
import { PageTitle } from "@/components/layout/page-title";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { TextField } from "@/components/ui/text-field";
import { focusFirstInvalid, hasErrors, readField, type FieldErrors } from "@/lib/forms";
import { validateEmail, validatePassword } from "@/lib/validation";

const FIELDS = ["email", "password"] as const;

function ArrowIcon() {
  return (
    <svg aria-hidden="true" viewBox="0 0 24 24" className="size-7" fill="none" stroke="currentColor" strokeWidth="2">
      <path d="M4 12h16m-6-6 6 6-6 6" />
    </svg>
  );
}

export function LoginPage() {
  const login = useLogin();
  const [errors, setErrors] = useState<FieldErrors<(typeof FIELDS)[number]>>({});
  const [remember, setRemember] = useState(true);

  function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = event.currentTarget;
    const data = new FormData(form);
    const email = readField(data, "email");
    const password = readField(data, "password");
    const found = { email: validateEmail(email), password: validatePassword(password) };

    setErrors(found);
    if (hasErrors(found)) {
      focusFirstInvalid(form, FIELDS, found);
      return;
    }
    login.mutate({ email: email.trim(), password, remember });
  }

  return (
    <>
      <PageTitle>Sign in</PageTitle>
      <h1 className="text-center text-2xl font-bold">Sign in</h1>

      <form noValidate onSubmit={handleSubmit} className="mt-8 flex flex-1 flex-col gap-4">
        <TextField label="Email" name="email" type="email" autoComplete="email" error={errors.email} />
        <TextField
          label="Password"
          name="password"
          type="password"
          autoComplete="current-password"
          error={errors.password}
        />

        <div className="flex justify-center">
          <GoogleButton />
        </div>

        <Checkbox label="Stay signed in" checked={remember} onCheckedChange={setRemember} />

        {login.error && <Alert>{login.error.message}</Alert>}

        <div className="mt-auto flex flex-col items-center gap-6 pt-8">
          <Button type="submit" disabled={login.isPending} className="size-16 p-0">
            <ArrowIcon />
            <span className="sr-only">{login.isPending ? "Signing in…" : "Sign in"}</span>
          </Button>
          <p className="text-sm text-muted-foreground">
            No account yet?{" "}
            <Link to="/register" className="font-medium text-primary underline">
              Create one
            </Link>
          </p>
        </div>
      </form>
    </>
  );
}
