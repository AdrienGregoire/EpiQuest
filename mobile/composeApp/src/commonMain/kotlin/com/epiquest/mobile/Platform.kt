/*
** EPITECH PROJECT, 2026
** Platform.kt
** File description:
** Platform-specific configuration declarations
*/

package com.ironandspell.mobile

import io.ktor.client.engine.HttpClientEngineFactory

expect val defaultApiBaseUrl: String

expect fun httpEngineFactory(): HttpClientEngineFactory<*>
