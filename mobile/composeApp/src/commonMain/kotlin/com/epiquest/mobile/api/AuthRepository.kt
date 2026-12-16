/*
** EPITECH PROJECT, 2026
** AuthRepository.kt
** File description:
** Authentication endpoints client
*/

package com.ironandspell.mobile.api

import io.ktor.client.request.setBody
import io.ktor.http.HttpMethod

class AuthRepository(
    private val client: ApiClient,
) {
    suspend fun register(
        username: String,
        email: String,
        password: String,
    ): UserResponse = client.send(HttpMethod.Post, "/auth/register") {
        setBody(RegisterRequest(username = username, email = email, password = password))
    }

    suspend fun login(
        email: String,
        password: String,
        remember: Boolean = true,
    ): UserResponse = client.send(HttpMethod.Post, "/auth/login") {
        setBody(LoginRequest(email = email, password = password, remember = remember))
    }

    suspend fun me(): UserResponse =
        client.send(HttpMethod.Get, "/auth/me")

    suspend fun logout() =
        client.sendNoContent(HttpMethod.Post, "/auth/logout")

    suspend fun logoutAll() =
        client.sendNoContent(HttpMethod.Post, "/auth/logout-all")
}
