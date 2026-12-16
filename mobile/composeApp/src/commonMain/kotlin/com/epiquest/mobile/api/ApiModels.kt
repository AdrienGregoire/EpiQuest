/*
** EPITECH PROJECT, 2026
** ApiModels.kt
** File description:
** Shared API DTOs and error types
*/

package com.ironandspell.mobile.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class RegisterRequest(
    val username: String,
    val email: String,
    val password: String,
)

@Serializable
data class LoginRequest(
    val email: String,
    val password: String,
    val remember: Boolean = true;
)

@Serializable
data class UserResponse(
    val id: String,
    val username: String,
    val email: String,
    @SerialName("created_at")
    val created_at: String,
)

class ApiException(
    val statusCode: Int,
    override val message: String,
) : Exception(message)
