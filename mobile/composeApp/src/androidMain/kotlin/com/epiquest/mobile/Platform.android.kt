/*
** EPITECH PROJECT, 2026
** Platform.android.kt
** File description:
** Android platform configuration
*/

package com.ironandspell.mobile

import io.ktor.client.engine.HttpClientEngineFactory
import io.ktor.client.engine.okhttp.OkHttp

actual val defaultApiBaseUrl: String = "http://10.0.2.2:8080"

actual fun httpEngineFactory(): HttpClientEngineFactory<*> = OkHttp
