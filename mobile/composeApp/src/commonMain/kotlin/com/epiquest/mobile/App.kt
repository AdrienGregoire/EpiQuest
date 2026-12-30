/*
** EPITECH PROJECT, 2026
** App.kt
** File description:
** Root Compose Multiplatform application
*/

package com.ironandspell.mobile

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import com.ironandspell.mobile.api.ApiClient
import com.ironandspell.mobile.api.AuthRepository
import com.ironandspell.mobile.api.CharacterRepository
import com.ironandspell.mobile.auth.AuthController
import com.ironandspell.mobile.auth.AuthUiState
import com.ironandspell.mobile.ui.CampaignsScreen
import com.ironandspell.mobile.ui.HomeScreen
import com.ironandspell.mobile.ui.LoginScreen
import com.ironandspell.mobile.ui.RegisterScreen

@Composable
fun App() {
    val scope = rememberCoroutineScope()
    val client = remember { ApiClient() }
    val characterRepo = remember(client) { CharacterRepository(client) }
    val controller = remember(scope) {
        val repo = AuthRepository(client)
        AuthController(repo, scope)
    }

    var showRegister by remember { mutableStateOf(false) }
    var showCampaigns by remember { mutableStateOf(false) }

    LaunchedEffect(controller) {
        controller.checkSession()
    }

    MaterialTheme {
        when (val state = controller.uiState) {
            AuthUiState.Loading -> {
                Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    CircularProgressIndicator()
                }
            }
            AuthUiState.Unauthenticated -> {
                if (showRegister) {
                    RegisterScreen(
                        isSubmitting = controller.isSubmitting,
                        errorMessage = controller.errorMessage,
                        onRegister = controller::register,
                        onNavigateToLogin = {
                            controller.clearError()
                            showRegister = false
                        },
                    )
                } else {
                    LoginScreen(
                        isSubmitting = controller.isSubmitting,
                        errorMessage = controller.errorMessage,
                        onLogin = controller::login,
                        onNavigateToRegister = {
                            controller.clearError()
                            showRegister = true
                        },
                    )
                }
            }
            is AuthUiState.Authenticated -> {
                if (showCampaigns) {
                    CampaignsScreen(repo = characterRepo, onExit = { showCampaigns = false })
                } else {
                    HomeScreen(
                        user = state.user,
                        isSubmitting = controller.isSubmitting,
                        onOpenCampaigns = { showCampaigns = true },
                        onLogout = controller::logout,
                    )
                }
            }
        }
    }
}
