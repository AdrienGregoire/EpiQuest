/*
** EPITECH PROJECT, 2026
** HomeScreen.kt
** File description:
** Authenticated home screen placeholder
*/

package com.ironandspell.mobile.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.ironandspell.mobile.api.UserResponse

@Composable
fun HomeScreen(
    user: UserResponse,
    isSubmitting: Boolean,
    onOpenCampaigns: () -> Unit,
    onLogout: (allDevices: Boolean) -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(24.dp),
        verticalArrangement = Arrangement.Center,
    ) {
        Text("Welcome, ${user.username}", style = MaterialTheme.typography.headlineMedium)
        Spacer(Modifier.height(8.dp))
        Text(user.email, style = MaterialTheme.typography.bodyMedium)

        Spacer(Modifier.height(24.dp))

        Button(onClick = onOpenCampaigns, modifier = Modifier.fillMaxWidth()) {
            Text("My campaigns")
        }

        Spacer(Modifier.height(8.dp))

        OutlinedButton(
            onClick = { onLogout(false) },
            enabled = !isSubmitting,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text("Log out")
        }

        Spacer(Modifier.height(8.dp))

        OutlinedButton(
            onClick = { onLogout(true) },
            enabled = !isSubmitting,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text("Log out all devices")
        }
    }
}
