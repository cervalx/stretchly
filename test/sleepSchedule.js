import assert from 'node:assert/strict'
import { getSleepOverride } from '../app/utils/sleepSchedule.js'

describe('Sleep schedule overrides', () => {
  const settings = {
    get: (key) => ({
      prepareSleepHour: 18,
      goSleepHour: 20,
      prepareSleepColor: '#C26A1B',
      goSleepColor: '#A63434'
    })[key]
  }

  it('returns null before 18:00 local time', () => {
    assert.equal(getSleepOverride(settings, new Date(2026, 0, 1, 9, 30)), null)
    assert.equal(getSleepOverride(settings, new Date(2026, 0, 1, 17, 59)), null)
  })

  it('returns prepare-sleep and orange from 18:00 to 19:59 local time', () => {
    assert.deepEqual(getSleepOverride(settings, new Date(2026, 0, 1, 18, 0)), {
      mode: 'prepare-sleep',
      color: '#C26A1B'
    })
    assert.deepEqual(getSleepOverride(settings, new Date(2026, 0, 1, 19, 59)), {
      mode: 'prepare-sleep',
      color: '#C26A1B'
    })
  })

  it('returns go-sleep and red from 20:00 to 23:59 local time', () => {
    assert.deepEqual(getSleepOverride(settings, new Date(2026, 0, 1, 20, 0)), {
      mode: 'go-sleep',
      color: '#A63434'
    })
    assert.deepEqual(getSleepOverride(settings, new Date(2026, 0, 1, 23, 59)), {
      mode: 'go-sleep',
      color: '#A63434'
    })
  })
})
