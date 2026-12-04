import assert from 'node:assert/strict'
import StatusMessages from '../app/utils/statusMessages.js'

describe('StatusMessages 3-break countdowns', () => {
  const settings = {
    get: (key) => ({ language: 'en' })[key]
  }
  const i18next = {
    t: (key) => ({
      'statusMessages.nextMiniBreak': 'Next Mini break',
      'statusMessages.nextLongBreak': 'Next Regular break',
      'statusMessages.nextExtendedBreak': 'Next Long break',
      'utils.inAbout': 'in about {{count}}'
    })[key] || key
  }
  const humanizeDuration = (ms) => `${Math.round(ms / 60000)} minutes`

  it('formats all 3 countdowns in trayMessage and trayTitle', () => {
    const status = new StatusMessages({
      breakPlanner: {
        scheduler: { reference: 'startMicrobreakNotification', timeLeft: 0 },
        dndManager: { isOnDnd: false },
        appExclusionsManager: { isSchedulerCleared: false },
        timeToNextBreak: 600000,
        timeToNextBreaks: {
          microbreak: 600000,
          break: 1920000,
          longBreak: 10800000
        },
        isPaused: false,
        breakNumber: 1,
        isLongBreak: false
      },
      settings,
      i18next,
      humanizeDuration
    })

    assert.equal(status.trayTitle, '10m | 32m | 3h')
    const lines = status.trayMessage.split('\n')
    assert.equal(lines.length, 3)
    assert.ok(lines[0].startsWith('Next Mini break'))
    assert.ok(lines[1].startsWith('Next Regular break'))
    assert.ok(lines[2].startsWith('Next Long break'))
  })

  it('returns empty trayTitle when paused or during a break', () => {
    const status = new StatusMessages({
      breakPlanner: {
        scheduler: { reference: 'finishMicrobreak', timeLeft: 10000 },
        dndManager: { isOnDnd: false },
        appExclusionsManager: { isSchedulerCleared: false },
        timeToNextBreak: null,
        timeToNextBreaks: { microbreak: null, break: null, longBreak: null },
        isPaused: false,
        breakNumber: 1,
        isLongBreak: false
      },
      settings,
      i18next,
      humanizeDuration
    })

    assert.equal(status.trayTitle, '')
  })
})
