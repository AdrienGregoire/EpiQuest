/*
** EPITECH PROJECT, 2026
** Choices.kt
** File description:
** chip selectors used by the creation form
*/

package com.ironandspell.mobile.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp

fun label(slug: String): String = slug.replace('-', ' ').replaceFirstChar { it.uppercase() }

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Chips(
    title: String,
    options: List<String>,
    selected: List<String>,
    text: (String) -> String = ::label,
    max: Int = 1,
    onChange: (List<String>) -> Unit,
) {
    val count = if (max > 1) " (${selected.size}/$max)" else ""
    Text(title + count, style = MaterialTheme.typography.titleSmall)
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        options.forEach { option ->
            val on = option in selected
            FilterChip(
                selected = on,
                enabled = on || max == 1 || selected.size < max,
                onClick = {
                    onChange(
                        when {
                            max == 1 -> listOf(option)
                            on -> selected - option
                            else -> selected + option
                        },
                    )
                },
                label = { Text(text(option)) },
            )
        }
    }
}

@Composable
fun Pick(
    title: String,
    options: List<String>?,
    value: String?,
    text: (String) -> String = ::label,
    onPick: (String) -> Unit,
) {
    if (options == null) return
    Chips(title, options, listOfNotNull(value), text) { onPick(it.first()) }
}
