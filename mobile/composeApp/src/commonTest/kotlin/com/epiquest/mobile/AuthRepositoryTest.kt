/*
** EPITECH PROJECT, 2026
** AuthRepositoryTest.kt
** File description:
** Unit tests for AuthRepository using Ktor MockEngine
*/

package com.ironandspell.mobile

import com.ironandspell.mobile.api.ApiClient
import com.ironandspell.mobile.api.ApiException
import com.ironandspell.mobile.api.AuthRepository
import io.ktor.client.engine.mock.MockEngine
import io.ktor.client.engine.mock.respond
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.headersOf
import kotlinx.coroutines.test.runTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

class AuthRepositoryTest {
    private val userJson = """
        {
          "id": "00000000-0000-0000-0000-000000000001",
          "username": "adrien",
          "email": "adrien@epiquest.local",
          "created_at": "2026-12-06T12:00:00Z"
        }
    """.trimIndent()

    @Test
    fun loginReturnsUserAndStoresCookie() = runTest {
        val engine = MockEngine { request ->
            assertEquals("/auth/login", request.url.encodedPath)
            respond(
                content = userJson,
                status = HttpStatusCode.OK,
                headers = headersOf(
                    HttpHeaders.ContentType to listOf("application/json"),
                    HttpHeaders.SetCookie to listOf("session=abc123; Path=/; HttpOnly"),
                ),
            )
        }

        val repo = AuthRepository(ApiClient("http://localhost:8080", engine))
        val user = repo.login("adrien@epiquest.local", "secret1234")
        assertEquals("adrien", user.username)
    }

    @Test
    fun loginUnauthorizedThrowsApiException() = runTest {
        val engine = MockEngine {
            respond(
                content = """{"error": "Invalid email or password"}""",
                status = HttpStatusCode.Unauthorized,
                headers = headersOf(HttpHeaders.ContentType to listOf("application/json")),
            )
        }

        val repo = AuthRepository(ApiClient("http://localhost:8080", engine))
        val err = assertFailsWith<ApiException> {
            repo.login("bad@epiquest.local", "wrong")
        }
        assertEquals(401, err.statusCode)
        assertEquals("Invalid email or password", err.message)
    }

    @Test
    fun registerCreatesUser() = runTest {
        val engine = MockEngine { request ->
            assertEquals("/auth/register", request.url.encodedPath)
            respond(
                content = userJson,
                status = HttpStatusCode.Created,
                headers = headersOf(HttpHeaders.ContentType to listOf("application/json")),
            )
        }

        val repo = AuthRepository(ApiClient("http://localhost:8080", engine))
        val user = repo.register("adrien", "adrien@epiquest.local", "secret1234")
        assertEquals("adrien@epiquest.local", user.email)
    }
}
