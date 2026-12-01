## [1.14.2](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.14.1...v1.14.2) (2026-12-01)


### Bug Fixes

* unban in the primary chat, not the applicant's DM ([79d3792](https://github.com/DASPRiD/telegram-bouncer-bot/commit/79d3792e29e8b41a6feaaff03fa1d16694f8d4ff))

## [1.14.1](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.14.0...v1.14.1) (2026-10-21)


### Bug Fixes

* suppress the unlinkable-name note when a username is shown ([8232423](https://github.com/DASPRiD/telegram-bouncer-bot/commit/8232423d50ddf724f9ca32384679a1c7c0ab99f6))

# [1.14.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.13.1...v1.14.0) (2026-10-19)


### Features

* explain unlinkable applicant names to moderators ([bbdb186](https://github.com/DASPRiD/telegram-bouncer-bot/commit/bbdb1862f7f4f105ad9cfd165d186e64cc087136))

## [1.13.1](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.13.0...v1.13.1) (2026-09-20)


### Bug Fixes

* reject /start while a join request awaits approval ([907fc0e](https://github.com/DASPRiD/telegram-bouncer-bot/commit/907fc0efb2d95286a90d033f5b4e7f9ff6e188b0))

# [1.13.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.12.0...v1.13.0) (2026-08-27)


### Bug Fixes

* **review:** decode the unban and approve action ([e33d2b8](https://github.com/DASPRiD/telegram-bouncer-bot/commit/e33d2b8cba099d8f2ce9b8efa5ae8ab3557210ac))


### Features

* **i18n:** allow restricting the supported languages ([e402cb0](https://github.com/DASPRiD/telegram-bouncer-bot/commit/e402cb05e00184923affad4be297adca38a92d08))
* **review:** keep reviewing after a contact request ([58574a1](https://github.com/DASPRiD/telegram-bouncer-bot/commit/58574a1714dd129f0978f2b2ebb07274e38f39c4))

# [1.12.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.11.2...v1.12.0) (2026-05-27)


### Features

* unpin oldest channel posts after a configurable limit ([68fb50d](https://github.com/DASPRiD/telegram-bouncer-bot/commit/68fb50d2ddd4bf445b22029cebd05ea7632f9206))

## [1.11.2](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.11.1...v1.11.2) (2026-04-16)


### Bug Fixes

* handle UserDeactivated API error alongside BotBlocked ([7d5d7f5](https://github.com/DASPRiD/telegram-bouncer-bot/commit/7d5d7f52fd6da93a5ac1c7c2a1e763ed9ce4e2c1))

## [1.11.1](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.11.0...v1.11.1) (2025-07-29)


### Bug Fixes

* do not load countersign list on startup ([b57d737](https://github.com/DASPRiD/telegram-bouncer-bot/commit/b57d737c4e9870733b134a047043f247912ac38a))

# [1.11.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.10.0...v1.11.0) (2025-07-29)


### Features

* add countersign scammer detection ([5cf6078](https://github.com/DASPRiD/telegram-bouncer-bot/commit/5cf607885625f3e199a1be60030c4666bc05b99d))

# [1.10.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.9.1...v1.10.0) (2025-06-14)


### Features

* add option to unban and approve a banned person ([ad1399e](https://github.com/DASPRiD/telegram-bouncer-bot/commit/ad1399ec0ccc56feac90f1886e96ee1e4eba6ba7))

## [1.9.1](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.9.0...v1.9.1) (2025-06-14)


### Bug Fixes

* quote parentheses in banned from chat message ([1ac3095](https://github.com/DASPRiD/telegram-bouncer-bot/commit/1ac309569bb3bc131fcf65887d5d7324864d9e89))

# [1.9.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.8.0...v1.9.0) (2025-02-13)


### Features

* add french translation ([129ef89](https://github.com/DASPRiD/telegram-bouncer-bot/commit/129ef89cfed2849563308080e3432582dc92cd35))

# [1.8.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.7.0...v1.8.0) (2024-12-06)


### Features

* add info to moderator message when user is banned from chat ([cb41230](https://github.com/DASPRiD/telegram-bouncer-bot/commit/cb41230e254ed59ad5067671ab1aa739185b5282))

# [1.7.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.6.1...v1.7.0) (2024-12-05)


### Features

* inform users when they are already a member of the primary chat ([5cae1bb](https://github.com/DASPRiD/telegram-bouncer-bot/commit/5cae1bba83356968cdbc64ae292f25614c752320))

## [1.6.1](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.6.0...v1.6.1) (2024-11-08)


### Bug Fixes

* remove markdown from plain text message ([b766816](https://github.com/DASPRiD/telegram-bouncer-bot/commit/b76681631da9d0eed65979af2851624f0b584882))

# [1.6.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.5.0...v1.6.0) (2024-11-08)


### Features

* detect when user has blocked the bot ([bcb5d2d](https://github.com/DASPRiD/telegram-bouncer-bot/commit/bcb5d2db1433717c6ee64378a0deb914218818cf))

# [1.5.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.4.1...v1.5.0) (2024-09-26)


### Features

* add request contact feature ([5fc519d](https://github.com/DASPRiD/telegram-bouncer-bot/commit/5fc519d35f0a7c8c655c20df1a3453369cab7ce0))

## [1.4.1](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.4.0...v1.4.1) (2024-09-01)


### Bug Fixes

* do not re-forward message on edits ([35f481e](https://github.com/DASPRiD/telegram-bouncer-bot/commit/35f481e09850c91944f1efb1bf4ff51e2f39eecc))

# [1.4.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.3.0...v1.4.0) (2024-08-25)


### Features

* add option to forward channel posts ([d2a4736](https://github.com/DASPRiD/telegram-bouncer-bot/commit/d2a47361dbd792cfc189fe70b794de6535e90d0a))

# [1.3.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.2.0...v1.3.0) (2024-08-12)


### Features

* add block feature ([b3ea4eb](https://github.com/DASPRiD/telegram-bouncer-bot/commit/b3ea4ebef36e3e96729a7ab150f3b43ae6cfaa86))

# [1.2.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.1.3...v1.2.0) (2024-07-28)


### Features

* preserve original user link when editing review message ([1a54f0a](https://github.com/DASPRiD/telegram-bouncer-bot/commit/1a54f0a65a849bd3bf92945077f9dc3cfd0a57a3))

## [1.1.3](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.1.2...v1.1.3) (2024-07-21)


### Bug Fixes

* properly escape edited review message ([f6f3ce9](https://github.com/DASPRiD/telegram-bouncer-bot/commit/f6f3ce93de15b1891328981d647018a0baef761f))

## [1.1.2](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.1.1...v1.1.2) (2024-07-21)


### Bug Fixes

* escape parantheses in display name ([cf2e9d6](https://github.com/DASPRiD/telegram-bouncer-bot/commit/cf2e9d68b959d36a6870c78e2375c9b3310cb3e6))

## [1.1.1](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.1.0...v1.1.1) (2024-07-21)


### Bug Fixes

* encode markdown display name in getter function ([442b461](https://github.com/DASPRiD/telegram-bouncer-bot/commit/442b461fbba20da1ff76c1c4db3ec453b33687ab))

# [1.1.0](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.0.3...v1.1.0) (2024-07-21)


### Bug Fixes

* escape markdown in review edit message ([f241b72](https://github.com/DASPRiD/telegram-bouncer-bot/commit/f241b7224acfed9b687038ea110589c760d69f57))


### Features

* add username to display name if available ([13a3469](https://github.com/DASPRiD/telegram-bouncer-bot/commit/13a3469bf89627e1df0956ddad2ffb13e3b8470b))

## [1.0.3](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.0.2...v1.0.3) (2024-07-21)


### Bug Fixes

* **Dockerfile:** add owned data directory to final image ([2719481](https://github.com/DASPRiD/telegram-bouncer-bot/commit/27194810c9dfd49064ac9f98fb88b2b567e641ea))

## [1.0.2](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.0.1...v1.0.2) (2024-07-21)


### Bug Fixes

* **Dockerfile:** touch main.rs to bust build cache and add missing source files ([52a421e](https://github.com/DASPRiD/telegram-bouncer-bot/commit/52a421e7206a28f6429a602ca1d68bc47321f8df))

## [1.0.1](https://github.com/DASPRiD/telegram-bouncer-bot/compare/v1.0.0...v1.0.1) (2024-07-21)


### Bug Fixes

* **Dockerfile:** fix issue where builder stage produces wrong binary ([cc0c751](https://github.com/DASPRiD/telegram-bouncer-bot/commit/cc0c75184801e5bdf8815e511274d5df4064c07a))
* **Dockerfile:** fix source builder path ([b210c72](https://github.com/DASPRiD/telegram-bouncer-bot/commit/b210c7294751176bf30cee193df25a2fa519177d))

# 1.0.0 (2024-07-20)


### Features

* initial commit ([6009fa6](https://github.com/DASPRiD/telegram-bouncer-bot/commit/6009fa60ea7b7d346fcc57f5b3341aa4bf3704b5))
