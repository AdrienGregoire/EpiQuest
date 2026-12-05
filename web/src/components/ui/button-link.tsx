/*
** EPITECH PROJECT, 2026
** button-link.tsx
** File description:
** button-styled link component
*/

import { Link, type LinkProps } from "react-router";
import { buttonStyles, type ButtonStyleOptions } from "@/components/ui/button";

export type ButtonLinkProps = Omit<LinkProps, "className"> & ButtonStyleOptions;

export function ButtonLink({ variant, size, className, ...props }: ButtonLinkProps) {
  return <Link className={buttonStyles({ variant, size, className })} {...props} />;
}
