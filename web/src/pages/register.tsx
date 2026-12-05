/*
** EPITECH PROJECT, 2026
** register.tsx
** File description:
** registration page
*/

import { useState, type FormEvent } from "react";
import { Link } from "react-router";
import { useRegister } from "@/api/auth";
import { PageTitle } from "@/components/layout/page-title";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { TextField } from "@/components/ui/text-field";
import { focusFirstInvalid, hasErrors, readField, type FieldErrors } from "@/lib/forms";
import { validateEmail, validateNewPassword, validateUsername } from "@/lib/validation";

const FIELDS = ["username", "email", "password"] as const;

export function RegisterPage() {
  const register = useRegister();
  const [errors, setErrors] = useState<FieldErrors<(typeof FIELDS)[number]>>({});

  function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = event.currentTarget;
    const data = new FormData(form);
    const username = readField(data, "username");
    const email = readField(data, "email");
    const password = readField(data, "password");
    const found = {
      username: validateUsername(username),
      email: validateEmail(email),
      password: validateNewPassword(password),
    };

    setErrors(found);
    if (hasErrors(found)) {
      focusFirstInvalid(form, FIELDS, found);
      return;
    }
    register.mutate({ username: username.trim(), email: email.trim(), password });
  }

  return (
    <>
      <PageTitle>Create an account</PageTitle>
      <h1 className="text-center text-2xl font-bold">Create an account</h1>

      <form noValidate onSubmit={handleSubmit} className="mt-8 flex flex-1 flex-col gap-4">
        <TextField label="Username" name="username" autoComplete="username" error={errors.username} />
        <TextField label="Email" name="email" type="email" autoComplete="email" error={errors.email} />
        <TextField
          label="Password"
          name="password"
          type="password"
          autoComplete="new-password"
          description="At least 8 characters."
          error={errors.password}
        />

        {register.error && <Alert>{register.error.message}</Alert>}

        <div className="mt-auto flex flex-col items-center gap-6 pt-8">
          <Button type="submit" disabled={register.isPending} className="w-full">
            {register.isPending ? "Creating your account…" : "Create account"}
          </Button>
          <p className="text-sm text-muted-foreground">
            Already have an account?{" "}
            <Link to="/login" className="font-medium text-primary underline">
              Sign in
            </Link>
          </p>
        </div>
      </form>
    </>
  );
}
