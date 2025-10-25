# 🦈 Token BDB - Buen Día Builders Token

Token fungible compatible con el estándar CAP-46 de Stellar, desarrollado en Soroban.

## 📋 Información del Token

- **Nombre:** Buen Día Builders Token
- **Símbolo:** BDB
- **Decimales:** 7
- **Red:** Stellar Testnet
- **Contract ID:** `CAXZXB4QVAFQKOOX3J5UQKJVIZNH4DMX6HWNVCPCN4BJTQDZFEY25SUD`

## 🔗 Enlaces

- [Ver en Stellar Explorer](https://stellar.expert/explorer/testnet/contract/CAXZXB4QVAFQKOOX3J5UQKJVIZNH4DMX6HWNVCPCN4BJTQDZFEY25SUD)
- [Documentación Soroban](https://soroban.stellar.org)
- [CAP-46 Spec](https://stellar.org/protocol/cap-46)

---

## 🏗️ Estructura del Proyecto

```
token_bdb/
├── src/
│   ├── lib.rs       # Contrato principal con todas las funciones
│   ├── storage.rs   # Definición de tipos de almacenamiento
│   └── errors.rs    # Definición de errores personalizados
├── target/          # Directorio de compilación (no subir a Git)
├── Cargo.toml       # Configuración del proyecto Rust
└── Cargo.lock       # Lock de dependencias
```

---

## ✨ Funcionalidades

### Funciones Principales

- ✅ **initialize** - Inicializa el token con metadatos y admin
- ✅ **mint** - Crea nuevos tokens (solo admin)
- ✅ **burn** - Destruye tokens existentes
- ✅ **transfer** - Transfiere tokens entre cuentas
- ✅ **approve** - Aprueba a otro usuario para gastar tokens
- ✅ **transfer_from** - Transfiere tokens en nombre de otro usuario
- ✅ **balance** - Consulta el balance de una cuenta
- ✅ **allowance** - Consulta el allowance entre dos cuentas
- ✅ **name** - Retorna el nombre del token
- ✅ **symbol** - Retorna el símbolo del token
- ✅ **decimals** - Retorna el número de decimales
- ✅ **total_supply** - Retorna el supply total
- ✅ **admin** - Retorna la dirección del administrador

---

## 🚀 Instalación y Configuración

### Requisitos Previos

- **WSL2** (Windows) o Linux/macOS
- **Rust** 1.74.0+
- **Stellar CLI** 21.0.0+
- **Target WASM:** `wasm32v1-none` ⚠️ **CRÍTICO**

### Paso 1: Instalar Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### Paso 2: Instalar Target WASM Correcto

```bash
rustup target add wasm32v1-none
```

⚠️ **IMPORTANTE:** Soroban requiere `wasm32v1-none`, NO `wasm32-unknown-unknown`

### Paso 3: Instalar Stellar CLI

```bash
cargo install --locked stellar-cli --features opt
```

### Paso 4: Verificar Instalación

```bash
rustc --version
stellar --version
rustup target list | grep wasm32v1-none
```

---

## 🔨 Compilación

### Compilar el Contrato

```bash
# Opción 1: Con Stellar CLI (recomendado)
stellar contract build

# Opción 2: Con Cargo directamente
cargo build --target wasm32v1-none --release
```

### Limpiar Compilaciones Anteriores

```bash
cargo clean
```

### Verificar el WASM Generado

```bash
ls -lh target/wasm32v1-none/release/token_bdb.wasm
```

---

## 🌐 Deploy en Testnet

### Paso 1: Generar Clave

```bash
stellar keys generate alice --network testnet
```

### Paso 2: Fondear Cuenta

```bash
stellar keys fund alice --network testnet
```

O manualmente en: https://laboratory.stellar.org/#account-creator?network=test

### Paso 3: Deploy del Contrato

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/token_bdb.wasm \
  --source alice \
  --network testnet
```

Guarda el `CONTRACT_ID` que devuelve.

### Paso 4: Inicializar el Token

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- initialize \
  --admin $(stellar keys address alice) \
  --name "Buen Dia Builders Token" \
  --symbol "BDB" \
  --decimals 7
```

---

## 💰 Usar el Token

### Mintear Tokens (Solo Admin)

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- mint \
  --to $(stellar keys address alice) \
  --amount 10000000000000
```

Esto crea 1,000,000 tokens (con 7 decimales)

### Consultar Balance

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- balance \
  --account $(stellar keys address alice)
```

### Transferir Tokens

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- transfer \
  --from $(stellar keys address alice) \
  --to <DIRECCION_DESTINATARIO> \
  --amount 1000000000
```

Esto transfiere 100 tokens (con 7 decimales)

### Aprobar Allowance

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- approve \
  --from $(stellar keys address alice) \
  --spender <DIRECCION_SPENDER> \
  --amount 1000000000
```

### Consultar Total Supply

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- total_supply
```

---

## 🐛 Solución de Problemas

### Error: "can't find crate for `core`"

**Causa:** Target WASM incorrecto

**Solución:**
```bash
rustup target add wasm32v1-none
```

### Error: "contract not found"

**Causa:** El contrato no está inicializado

**Solución:** Ejecuta la función `initialize` primero

### Error: Tipos ambiguos en `checked_add`

**Causa:** Falta especificar el tipo `i128` explícitamente

**Solución:** Ya está corregido en este repositorio. Las variables `current_balance`, `to_balance`, y `allowance` tienen el tipo `: i128` especificado.

### Advertencias sobre `env.events().publish()` deprecado

Estas son solo advertencias, no errores. El contrato funciona perfectamente. En versiones futuras se puede migrar a `#[contractevent]`.

---

## 📦 Dependencias

```toml
[dependencies]
soroban-sdk = "23.0.2"

[dev-dependencies]
soroban-sdk = { version = "23.0.2", features = ["testutils"] }
```

---

## 🔐 Características de Seguridad

- ✅ Verificación de autorización en funciones críticas
- ✅ Validación de inputs (amounts > 0, metadatos no vacíos)
- ✅ Protección contra overflow con `checked_add` y `checked_sub`
- ✅ Prevención de transferencias a sí mismo
- ✅ Control de acceso (solo admin puede mintear)
- ✅ TTL management para storage persistente

---

## 📚 Recursos Adicionales

- [Soroban Documentation](https://soroban.stellar.org)
- [Stellar Developers](https://developers.stellar.org)
- [CAP-46 Token Standard](https://stellar.org/protocol/cap-46)
- [Rust Book](https://doc.rust-lang.org/book/)

---

## 🤝 Contribuciones

Las contribuciones son bienvenidas. Por favor:

1. Fork el proyecto
2. Crea una rama para tu feature (`git checkout -b feature/AmazingFeature`)
3. Commit tus cambios (`git commit -m 'Add some AmazingFeature'`)
4. Push a la rama (`git push origin feature/AmazingFeature`)
5. Abre un Pull Request

---

## 📄 Licencia

Este proyecto está bajo la Licencia MIT.

---

## 🦈 Créditos

Desarrollado por las **Tiburonas** - Buen Día Builders

---

## 🎯 Estado del Proyecto

- [x] Contrato implementado
- [x] Compilación exitosa
- [x] Deploy en testnet
- [x] Funciones testeadas
- [ ] Tests unitarios completos
- [ ] Deploy en mainnet
- [ ] Auditoría de seguridad

---

**Versión:** 0.1.0  
**Última actualización:** Octubre 2024