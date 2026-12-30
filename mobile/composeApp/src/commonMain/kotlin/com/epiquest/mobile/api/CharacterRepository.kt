/*
** EPITECH PROJECT, 2026
** CharacterRepository.kt
** File description:
** campaign list and character creation endpoints
*/

package com.ironandspell.mobile.api

import io.ktor.client.request.setBody
import io.ktor.http.HttpMethod

class CharacterRepository(private val client: ApiClient) {
    suspend fun campaigns(): List<CampaignDto> =
        client.send<List<CampaignDto>>(HttpMethod.Get, "/campaigns") +
            client.send<List<CampaignDto>>(HttpMethod.Get, "/campaigns/joined")

    suspend fun characters(campaignId: String): List<CharacterSummary> =
        client.send(HttpMethod.Get, "/campaigns/$campaignId/characters")

    suspend fun options(campaignId: String): CharacterOptions =
        client.send(HttpMethod.Get, "/campaigns/$campaignId/character-options")

    suspend fun create(campaignId: String, draft: CreationDraft): CharacterSummary =
        client.send(HttpMethod.Post, "/campaigns/$campaignId/characters") { setBody(draft) }
}
