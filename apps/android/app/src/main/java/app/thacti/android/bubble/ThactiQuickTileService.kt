package app.thacti.android.bubble

import android.service.quicksettings.Tile
import android.service.quicksettings.TileService

/**
 * Quick Settings Tile to pause/resume Thacti Floating Bubble in 1 tap.
 */
class ThactiQuickTileService : TileService() {
    override fun onStartListening() {
        super.onStartListening()
        refreshTile()
    }

    override fun onClick() {
        super.onClick()
        ThactiBubbleService.bubbleEnabledByTile = !ThactiBubbleService.bubbleEnabledByTile
        refreshTile()
    }

    private fun refreshTile() {
        val tile = qsTile ?: return
        tile.state = if (ThactiBubbleService.bubbleEnabledByTile) {
            Tile.STATE_ACTIVE
        } else {
            Tile.STATE_INACTIVE
        }
        tile.label = if (ThactiBubbleService.bubbleEnabledByTile) {
            "Thacti เปิด"
        } else {
            "Thacti พักอยู่"
        }
        tile.updateTile()
    }
}
