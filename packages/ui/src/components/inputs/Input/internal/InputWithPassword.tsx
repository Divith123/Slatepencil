"use client";

import { PasswordInput } from "../../PasswordInput/PasswordInput";
import { Input as BaseInput } from "../Input";

/** `Input.Password` keeps the reveal toggle one property away from the plain field. */
export const Input = Object.assign(BaseInput, { Password: PasswordInput });
