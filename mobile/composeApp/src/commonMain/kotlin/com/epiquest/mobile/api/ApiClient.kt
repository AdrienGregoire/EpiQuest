/*
** EPITECH PROJECT, 2026
** ApiClient.kt
** File description:
** Ktor HTTP client with JSON serialization and session cookies
*/

package com.ironandspell.mobile.api

import com.ironandspell.mobile.defaultApiBaseUrl
import com.ironandspell.mobile.httpEngineFactory
import io.ktor.client.HttpClient
import io.ktor.client.call.body
import io.ktor.client.engine.HttpClientEngine
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation
import io.ktor.client.plugins.cookies.AcceptAllCookiesStorage
import io.ktor.client.plugins.cookies.HttpCookies
import io.ktor.client.plugins.defaultRequest
import io.ktor.client.request.HttpRequestBuilder
import io.ktor.client.request.request
import io.ktor.client.statement.HttpResponse
import io.ktor.client.statement.bodyAsText
import io.ktor.http.ContentType
import io.ktor.http.HttpMethod
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import io.ktor.serialization.kotlinx.json.json
import kotlinx.serialization.json.Json

class ApiClient(
    private val baseUrl: String = defaultApiBaseUrl,
    engine: HttpClientEngine? = null,
) {
    private val jsonConfig = Json {
        ignoreUnknownKeys = true
        isLenient = true
    }

    val http: HttpClient = if (engine != null) {
        HttpClient(engine) { configure() }
    } else {
        HttpClient(httpEngineFactory()) { configure() }
    }

    private fun io.ktor.client.HttpClientConfig<*>.configure() {
        install(ContentNegotiation) {
            json(jsonConfig)
        }
        install(HttpCookies) {
            storage = AcceptAllCookiesStorage()
        }
        defaultRequest {
            url(baseUrl)
            contentType(ContentType.Application.Json)
        }
    }

    suspend inline fun <reified T> send(
        method: HttpMethod,
        path: String,
        crossinline block: HttpRequestBuilder.() -> Unit = {},
    ): T {
        val response = http.request(path) {
            this.method = method
            block()
        }
        ensureSuccess(response)
        return response.body()
    }

    suspend fun sendNoContent(
        method: HttpMethod,
        path: String,
        block: HttpRequestBuilder.() -> Unit = {},
    ) {
        val response = http.request(path) {
            this.method = method
            block()
        }
        ensureSuccess(response)
    }

    suspend fun ensureSuccess(response: HttpResponse) {
        if (response.status.isSuccess()) return

        val raw = response.bodyAsText()
        val parsedMessage = runCatching {
            jsonConfig.decodeFromString<ApiErrorBody>(raw).error
        }.getOrNull()

        throw ApiException(
            statusCode = response.status.value,
            message = parsedMessage ?: "HTTP ${response.status.value}",
        )
    }

    fun close() {
        http.close()
    }
}
