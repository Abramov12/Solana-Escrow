# Solana Escrow

[English](#english) | [Русский](#русский)

## English

An escrow project on Solana built with Rust and Anchor.

The project allows two users to exchange SPL tokens through a smart contract without having to trust a third party.

### Network

The current version of the project runs on:

```text
Solana Devnet

Current program address -> 7N8gcK8wm8uwVHVZtZs3s9KoxCmLd8tvLyLo8sFQpKYc
```

See [Overview.md](Overview.md) for screenshots.

### Project idea

The idea came from personal experience.

I once used an escrow service where the intermediary was a person rather than a smart contract. Both parties trusted that person with their assets, and the intermediary charged a fee for handling the exchange.

I became interested in implementing a similar mechanism without having to trust a particular person.

That led to an escrow implementation on Solana, where the program enforces the terms of the trade and executes the exchange atomically.

### How it works

A trade has two participants:

- **Sender** — creates the trade and locks their tokens in escrow.
- **Receiver** — can accept or reject the proposed trade.

Each trade has a `Holder` PDA that stores its terms and acts as the authority for the escrow token account.

### Creating a trade

The Sender specifies:

- the Receiver's address;
- the mint of the token they want to send;
- the amount of tokens to send;
- the mint of the token they want to receive;
- the amount of tokens they want to receive.

When the trade is created, the program:

1. Creates the `Holder` PDA.
2. Creates an Associated Token Account for the Holder.
3. Transfers the Sender's tokens to that token account.
4. Stores the terms of the trade in `Holder`.

The tokens are then controlled by the program.

### Holder PDA

The Holder PDA is derived from:

```rust
[
    b"ESCROW",
    sender.key().as_ref(),
    receiver.key().as_ref(),
]
```

In the current implementation, this means that only one active trade can exist between a given `Sender / Receiver` pair at a time.

### Accepting a trade

The Receiver can load a trade and inspect its terms.

If the Receiver accepts it, the program performs the following operations in a single transaction:

1. Transfers the required tokens from the Receiver to the Sender.
2. Transfers the tokens from the Holder ATA to the Receiver.
3. Closes the Holder ATA.
4. Closes the Holder PDA.

The trade is executed atomically.

Either all operations succeed, or the entire transaction is rolled back.

After a successful exchange, the temporary escrow accounts are closed.

### Rejecting a trade

The Receiver can also reject a trade.

In that case:

1. The locked tokens are returned to the Sender.
2. The Holder ATA is closed.
3. The Holder PDA is closed.

The Sender therefore gets their tokens back if the Receiver does not want to participate in the exchange.

### Closing accounts

Once a trade is completed, its temporary escrow accounts are no longer needed.

The program closes:

- the Holder token account;
- the Holder PDA.

This returns the SOL used for rent.

The users' regular ATAs are not closed.

### Technologies

#### On-chain

- Rust
- Solana
- Anchor
- SPL Token Program
- Associated Token Program
- PDA
- CPI

#### Frontend

- React
- TypeScript
- Vite
- Anchor TypeScript Client
- Solana Wallet Adapter
- SPL Token JavaScript SDK

The frontend interacts with the program deployed on Solana Devnet.

### Use of AI

I independently implemented the on-chain part of the project, including the escrow architecture, PDA handling, SPL Token Program interactions, and instruction logic.

AI was used as a tool and assistant during frontend development:

- React / TypeScript;
- Solana Wallet integration;
- building client transactions;
- working with the Anchor TypeScript Client;
- UI;
- frontend debugging.

AI was also used to discuss some technical decisions, investigate errors, and assist with debugging during development.

#### Requirements

To work with the project, you will need:

- Rust;
- Solana CLI;
- Anchor;
- Node.js;
- npm;
- a Solana wallet.

Configure your own RPC endpoint for the frontend using:

```env
VITE_SOLANA_RPC_URL=https://your-devnet-rpc-url
```

### Security

The smart contract has not undergone a professional security audit.

---

## Русский

Escrow-проект на Solana, написанный с использованием Rust и Anchor.

Проект позволяет двум пользователям обмениваться SPL-токенами через смарт-контракт без необходимости доверять третьей стороне.

### Network

Текущая версия проекта работает в:

```text
Solana Devnet

Текущий адрес контракта -> 7N8gcK8wm8uwVHVZtZs3s9KoxCmLd8tvLyLo8sFQpKYc
```
Скриншоты доступны в [Overview.md](Overview.md).

### Идея проекта

Идея проекта появилась из личного опыта.

Когда-то я сам пользовался услугами escrow-сервиса, но в том случае escrow был не смарт-контрактом, а обычным человеком-посредником. Обе стороны сделки доверяли ему активы, а за проведение обмена он брал комиссию.

Мне стало интересно, как можно реализовать похожий механизм без необходимости доверять конкретному человеку.

Так появилась идея реализовать escrow через Solana, где условия сделки контролируются программой, а обмен выполняется атомарно.

### Как работает проект

В сделке участвуют две стороны:

- **Sender** — создаёт сделку и блокирует свои токены в escrow.
- **Receiver** — может принять или отклонить предложенную сделку.

Для каждой сделки создаётся PDA `Holder`, который хранит условия сделки и является authority для escrow token account.

### Создание сделки

Sender указывает:

- адрес Receiver;
- mint токена, который хочет отправить;
- количество отправляемых токенов;
- mint токена, который хочет получить;
- количество токенов, которое хочет получить.

После создания сделки программа:

1. Создаёт `Holder PDA`.
2. Создаёт Associated Token Account для Holder.
3. Переводит токены Sender в этот token account.
4. Сохраняет условия сделки в `Holder`.

После этого токены находятся под контролем программы.

### Holder PDA

Holder PDA вычисляется из:

```rust
[
    b"ESCROW",
    sender.key().as_ref(),
    receiver.key().as_ref(),
]
```

В текущей реализации это означает, что между одной парой `Sender / Receiver` одновременно может существовать только одна активная сделка.

### Принятие сделки

Receiver может загрузить сделку и посмотреть её условия.

Если Receiver принимает сделку, программа в рамках одной транзакции:

1. Переводит требуемые токены от Receiver к Sender.
2. Переводит токены из Holder ATA к Receiver.
3. Закрывает Holder ATA.
4. Закрывает Holder PDA.

Сделка выполняется атомарно.

То есть либо выполняются все операции, либо вся транзакция откатывается.

После успешного обмена временные escrow-аккаунты закрываются.

### Отклонение сделки

Receiver также может отказаться от сделки.

В этом случае:

1. Заблокированные токены возвращаются Sender.
2. Holder ATA закрывается.
3. Holder PDA закрывается.

То есть Sender снова получает свои токены, если Receiver не хочет участвовать в обмене.

### Закрытие аккаунтов

После завершения сделки временные escrow accounts больше не нужны.

Поэтому программа закрывает:

- Holder token account;
- Holder PDA.

Это позволяет вернуть SOL, использованные для rent.

Обычные пользовательские ATA при этом не закрываются.

### Используемые технологии

#### On-chain

- Rust
- Solana
- Anchor
- SPL Token Program
- Associated Token Program
- PDA
- CPI

#### Frontend

- React
- TypeScript
- Vite
- Anchor TypeScript Client
- Solana Wallet Adapter
- SPL Token JavaScript SDK

Frontend взаимодействует с программой, развёрнутой в Solana Devnet.

### Использование AI

On-chain часть проекта, архитектуру escrow, работу с PDA, SPL Token Program и логику инструкций я реализовывал самостоятельно.

AI использовался как инструмент и помощник во время разработки frontend части:

- React / TypeScript;
- интеграция Solana Wallet;
- построение клиентских транзакций;
- работа с Anchor TypeScript Client;
- UI;
- frontend debugging.

Также AI использовался для обсуждения некоторых технических решений, поиска причин ошибок и debugging во время разработки.

#### Требования

Для работы с проектом понадобятся:

- Rust;
- Solana CLI;
- Anchor;
- Node.js;
- npm;
- Solana Wallet.


Для frontend укажите собственный RPC endpoint:

```env
VITE_SOLANA_RPC_URL=https://your-devnet-rpc-url
```

### Безопасность

Smart contract не проходил профессиональный security audit.
