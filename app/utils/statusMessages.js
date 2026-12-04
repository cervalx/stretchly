import { formatTimeIn } from './utils.js'

class StatusMessages {
  constructor ({ breakPlanner, settings, i18next, humanizeDuration }) {
    this.reference = breakPlanner.scheduler.reference
    this.doNotDisturb = breakPlanner.dndManager.isOnDnd
    this.appExclusionPause = breakPlanner.appExclusionsManager.isSchedulerCleared
    this.timeLeft = breakPlanner.scheduler.timeLeft
    this.timeToNextBreak = breakPlanner.timeToNextBreak
    this.timeToNextBreaks = breakPlanner.timeToNextBreaks
    this.isPaused = breakPlanner.isPaused
    this.breakNumber = breakPlanner.breakNumber
    this.isLongBreak = breakPlanner.isLongBreak
    this.settings = settings
    this.i18next = i18next
    this.humanizeDuration = humanizeDuration
  }

  get trayMessage () {
    let message = ''
    if (this.reference === 'finishMicrobreak' || this.reference === 'finishBreak') {
      return message
    }

    if (this.isPaused) {
      if (this.timeLeft) {
        message += this.i18next.t('statusMessages.paused') + ' - ' +
          this.i18next.t('statusMessages.resuming') + ' ' +
          formatTimeIn(this.timeLeft, this.settings.get('language'), this.i18next, this.humanizeDuration)
        return message
      } else {
        message += this.i18next.t('statusMessages.paused') + ' ' +
          this.i18next.t('statusMessages.indefinitely')
        return message
      }
    }

    if (this.doNotDisturb) {
      message += this.i18next.t('statusMessages.paused') + ' - ' + this.i18next.t('statusMessages.dndMode')
      return message
    }

    if (this.appExclusionPause) {
      message += this.i18next.t('statusMessages.paused') + ' - ' + this.i18next.t('statusMessages.appExclusion')
      return message
    }

    if (this.reference === 'startBreak' || this.reference === 'startBreakNotification' ||
      this.reference === 'startMicrobreak' || this.reference === 'startMicrobreakNotification') {
      const lang = this.settings.get('language')
      const lines = []
      const breaks = this.timeToNextBreaks || {}
      if (breaks.microbreak !== null && breaks.microbreak !== undefined) {
        lines.push(this.i18next.t('statusMessages.nextMiniBreak') + ' ' +
          formatTimeIn(breaks.microbreak, lang, this.i18next, this.humanizeDuration))
      }
      if (breaks.break !== null && breaks.break !== undefined) {
        lines.push(this.i18next.t('statusMessages.nextLongBreak') + ' ' +
          formatTimeIn(breaks.break, lang, this.i18next, this.humanizeDuration))
      }
      if (breaks.longBreak !== null && breaks.longBreak !== undefined) {
        lines.push(this.i18next.t('statusMessages.nextExtendedBreak') + ' ' +
          formatTimeIn(breaks.longBreak, lang, this.i18next, this.humanizeDuration))
      }
      return lines.join('\n')
    }

    return message
  }

  get trayTitle () {
    if (this.reference === 'finishMicrobreak' || this.reference === 'finishBreak' ||
      this.isPaused || this.doNotDisturb || this.appExclusionPause) {
      return ''
    }
    const breaks = this.timeToNextBreaks || {}
    return [breaks.microbreak, breaks.break, breaks.longBreak]
      .filter(ms => ms !== null && ms !== undefined)
      .map(formatCompactDuration)
      .join(' | ')
  }
}

function formatCompactDuration (ms) {
  const totalMinutes = Math.ceil(ms / 60000)
  if (totalMinutes <= 0) return '<1m'
  if (totalMinutes < 60) return `${totalMinutes}m`
  const hours = Math.floor(totalMinutes / 60)
  const minutes = totalMinutes % 60
  return minutes > 0 ? `${hours}h${minutes}m` : `${hours}h`
}

export default StatusMessages
