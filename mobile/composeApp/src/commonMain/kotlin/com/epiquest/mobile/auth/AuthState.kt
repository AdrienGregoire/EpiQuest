/*
** EPITECH PROJECT, 2026
** AuthState.kt
** File description:
** Authentication state and controller
*/

package com.ironandspell.mobile.auth

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.ironandspell.mobile.api.ApiException
import com.ironandspell.mobile.api.AuthRepository
import com.ironandspell.mobile.api.UserResponse
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

sealed interface AuthUiState {
    data object Loading : AuthUiState
    data object Unauthenticated : AuthUiState
    data class Authenticated(val user: UserResponse) : AuthUiState
}

class AuthController(
    private val repo: AuthRepository,
    private val scope: CoroutineScope,
) {
    var uiState by mutableStateOf<AuthUiState>(AuthUiState.Loading)
        private set

    var errorMessage by mutableStateOf<String?>(null)
        private set

    var isSubmitting by mutableStateOf(false)
        private set

    fun checkSession() {
        scope.launch {
            uiState = AuthUiState.Loading
            uiState = try {
                AuthUiState.Authenticated(repo.me())
            } catch (_: Exception) {
                AuthUiState.Unauthenticated
            }
        }
    }

    fun login(email: String, password: String, remember: Boolean = true) {
        scope.launch {
            isSubmitting = true
            errorMessage = null
            try {
                val user = repo.login(email.trim(), password, remember)
                uiState = AuthUiState.Authenticated(user)
            } catch (e: ApiException) {
                errorMessage = e.message
            } catch (e: Exception) {
                errorMessage = e.message ?: "Network error"
            } finally {
                isSubmitting = false
            }
        }
    }

    fun register(username: String, email: String, password: String) {
        scope.launch {
            isSubmitting = true
            errorMessage = null
            try {
                repo.register(username.trim(), email.trim(), password)
                val user = repo.login(email.trim(), password, remember = true)
                uiState = AuthUiState.Authenticated(user)
            } catch (e: ApiException) {
                errorMessage = e.message
            } catch (e: Exception) {
                errorMessage = e.message ?: "Network error"
            } finally {
                isSubmitting = false
            }
        }
    }

    fun logout(allDevices: Boolean = false) {
        scope.launch {
            isSubmitting = true
            errorMessage = null
            try {
                if (allDevices) repo.logoutAll() else repo.logout()
                uiState = AuthUiState.Unauthenticated
            } catch (e: Exception) {
                errorMessage = e.message ?: "Logout failed"
            } finally {
                isSubmitting = false
            }
        }
    }

    fun clearError() {
        errorMessage = null
    }
}
