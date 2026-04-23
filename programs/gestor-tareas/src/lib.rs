use anchor_lang::prelude::*;

declare_id!("7gHk9LpQ2xZp8uTbVjX3Zk8uY9mLhX2n5QkCwnkABCD");

/// Modulo principal del programa.
/// Aqui se definen todas las funciones que interactuan con la blockchain.
#[program]
pub mod gestor_tareas {
    use super::*;

    /// Crear una nueva tarea
    ///
    /// Esta funcion permite a un usuario registrar una tarea en la blockchain.
    /// La tarea queda asociada a su wallet (autoridad).
    ///
    /// Parametros:
    /// - descripcion: texto que describe la tarea
    pub fn crear_tarea(
        ctx: Context<CrearTarea>,
        descripcion: String,
    ) -> Result<()> {

        // Validamos que la descripción no sea demasiado larga
        // Esto es importante para evitar errores de almacenamiento
        require!(descripcion.len() <= 100, ErrorCode::TextoMuyLargo);

        // Obtenemos la cuenta donde se almacenará la tarea
        let tarea = &mut ctx.accounts.tarea;

        // Guardamos la información en la cuenta
        tarea.autoridad = ctx.accounts.usuario.key(); // quien crea la tarea
        tarea.descripcion = descripcion;              // descripción de la tarea
        tarea.completada = false;                     // por defecto no está completada

        // Mensaje que aparece en los logs de la transacción
        msg!("📝 Tarea creada correctamente");

        Ok(())
    }

    /// ✅ Marcar una tarea como completada
    ///
    /// Solo el dueño (autoridad) puede realizar esta acción.
    pub fn completar_tarea(ctx: Context<ModificarTarea>) -> Result<()> {

        let tarea = &mut ctx.accounts.tarea;

        // Verificamos que la tarea no esté ya completada
        require!(!tarea.completada, ErrorCode::TareaYaCompletada);

        // Cambiamos el estado
        tarea.completada = true;

        msg!("✅ Tarea completada");

        Ok(())
    }

    /// 🔄 Actualizar la descripción de una tarea
    ///
    /// Permite modificar el contenido de la tarea mientras no esté completada.
    pub fn actualizar_tarea(
        ctx: Context<ModificarTarea>,
        nueva_descripcion: String,
    ) -> Result<()> {

        // Validación de longitud
        require!(nueva_descripcion.len() <= 100, ErrorCode::TextoMuyLargo);

        let tarea = &mut ctx.accounts.tarea;

        // No se puede editar una tarea ya finalizada
        require!(!tarea.completada, ErrorCode::TareaYaCompletada);

        // Actualizamos la descripción
        tarea.descripcion = nueva_descripcion;

        msg!("🔄 Tarea actualizada");

        Ok(())
    }

    /// 🗑️ Eliminar una tarea
    ///
    /// Esta función cierra la cuenta en la blockchain y devuelve los fondos
    /// (rent) al usuario que la creó.
    pub fn eliminar_tarea(_ctx: Context<EliminarTarea>) -> Result<()> {

        // No es necesario modificar datos, Anchor se encarga del cierre
        msg!("🗑️ Tarea eliminada correctamente");

        Ok(())
    }
}

/// 📦 Contexto para crear una tarea
///
/// Define qué cuentas son necesarias para ejecutar la instrucción.
#[derive(Accounts)]
pub struct CrearTarea<'info> {

    /// Cuenta donde se almacenará la tarea
    ///
    /// - init: indica que se va a crear
    /// - payer: quién paga la creación
    /// - space: tamaño reservado en memoria
    #[account(
        init,
        payer = usuario,
        space = Tarea::LEN
    )]
    pub tarea: Account<'info, Tarea>,

    /// Usuario que ejecuta la acción (firma obligatoria)
    #[account(mut)]
    pub usuario: Signer<'info>,

    /// Programa del sistema de Solana (necesario para crear cuentas)
    pub system_program: Program<'info, System>,
}

/// 🔧 Contexto para modificar una tarea
#[derive(Accounts)]
pub struct ModificarTarea<'info> {

    /// Cuenta de la tarea que será modificada
    ///
    /// - mut: permite cambios
    /// - has_one: valida que la autoridad coincida
    #[account(
        mut,
        has_one = autoridad
    )]
    pub tarea: Account<'info, Tarea>,

    /// Usuario que debe ser el dueño de la tarea
    pub autoridad: Signer<'info>,
}

/// ❌ Contexto para eliminar una tarea
#[derive(Accounts)]
pub struct EliminarTarea<'info> {

    /// Cuenta de la tarea a eliminar
    ///
    /// - close: cierra la cuenta y devuelve fondos
    /// - has_one: asegura que solo el dueño puede eliminar
    #[account(
        mut,
        close = autoridad,
        has_one = autoridad
    )]
    pub tarea: Account<'info, Tarea>,

    /// Usuario que recibirá los fondos al cerrar la cuenta
    #[account(mut)]
    pub autoridad: Signer<'info>,
}

/// 🧱 Estructura de datos de una tarea
///
/// Representa cómo se guarda la información en la blockchain.
#[account]
pub struct Tarea {
    pub autoridad: Pubkey,     // Wallet del creador
    pub descripcion: String,   // Contenido de la tarea
    pub completada: bool,      // Estado de la tarea
}

/// 📏 Tamaño de la cuenta
///
/// Se calcula manualmente para evitar errores en Solana.
/// Incluye:
/// - 8 bytes (discriminador de Anchor)
/// - 32 bytes (Pubkey)
/// - 4 + 100 (String)
/// - 1 (bool)
impl Tarea {
    pub const LEN: usize = 8 + 32 + (4 + 100) + 1;
}

/// ⚠️ Manejo de errores personalizados
///
/// Permite lanzar mensajes claros cuando algo falla.
#[error_code]
pub enum ErrorCode {

    /// Se lanza cuando el texto excede el tamaño permitido
    #[msg("El texto es demasiado largo")]
    TextoMuyLargo,

    /// Se lanza cuando se intenta modificar una tarea ya completada
    #[msg("La tarea ya fue completada")]
    TareaYaCompletada,
}