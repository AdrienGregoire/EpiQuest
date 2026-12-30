/*
** EPITECH PROJECT, 2026
** CampaignsScreen.kt
** File description:
** campaigns, own characters and entry to the creation
*/

package com.ironandspell.mobile.ui

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.ironandspell.mobile.api.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

@Composable
fun CampaignsScreen(repo: CharacterRepository, onExit: () -> Unit) {
    val scope = rememberCoroutineScope()
    var campaigns by remember { mutableStateOf<List<CampaignDto>?>(null) }
    var campaign by remember { mutableStateOf<CampaignDto?>(null) }
    var characters by remember { mutableStateOf<List<CharacterSummary>>(emptyList()) }
    var options by remember { mutableStateOf<CharacterOptions?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var busy by remember { mutableStateOf(false) }

    fun launchTask(block: suspend () -> Unit) {
        scope.launch {
            busy = true
            error = null
            try {
                block()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                error = e.message ?: "Network error"
            } finally {
                busy = false
            }
        }
    }

    LaunchedEffect(repo) { launchTask { campaigns = repo.campaigns() } }

    val current = campaign
    val form = options
    if (current != null && form != null) {
        CharacterCreationScreen(
            options = form,
            isSubmitting = busy,
            errorMessage = error,
            onSubmit = { draft ->
                launchTask {
                    val created = repo.create(current.id, draft)
                    characters = characters + created
                    options = null
                }
            },
            onBack = {
                options = null
                error = null
            },
        )
        return
    }

    Column(
        modifier = Modifier.fillMaxSize().safeDrawingPadding().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        TextButton(onClick = { if (current == null) onExit() else campaign = null }) { Text("Back") }
        Text(current?.name ?: "My campaigns", style = MaterialTheme.typography.headlineMedium)
        if (busy) CircularProgressIndicator()
        error?.let { Text(it, color = MaterialTheme.colorScheme.error) }
        if (current == null) {
            if (campaigns?.isEmpty() == true) Text("No campaign yet. Create or join one on the web app.")
            campaigns?.forEach { item ->
                OutlinedButton(
                    onClick = {
                        campaign = item
                        characters = emptyList()
                        launchTask { characters = repo.characters(item.id) }
                    },
                    enabled = !busy,
                    modifier = Modifier.fillMaxWidth(),
                ) { Text(item.name) }
            }
        } else {
            characters.forEach {
                Text("${it.name} — ${it.species_name} ${it.class_name}, level ${it.level}, HP ${it.max_hp}, AC ${it.armor_class}")
            }
            Button(onClick = { launchTask { options = repo.options(current.id) } }, enabled = !busy) {
                Text("New character")
            }
        }
    }
}
