/*
** EPITECH PROJECT, 2026
** Platform.ios.kt
** File description:
** iOS platform configuration
*/

package com.ironandspell.mobile

import io.ktor.client.engine.HttpClientEngineFactory
import io.ktor.client.engine.darwin.Darwin

actual val defaultApiBaseUrl: String = "http://localhost:8080"

actual fun httpEngineFactory(): HttpClientEngineFactory<*> = Darwin
